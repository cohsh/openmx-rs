// Original source: source/neb.c.
// /**********************************************************************
//   neb.c:
//
//      neb is a program to perform the nudged elastic band (NEB) method
//      for finding a minimum energy path (MEP) connecting two structures,
//      which is based on JCP 113, 9978 (2000).
//
//   Log of neb.c:
//
//      Apr./06/2011  Released by T. Ozaki
//      Feb./01/2013  Modified by Y. Kubota (supervised by Prof. F. Ishii)
//      Feb./17/2015  Modified by T. Ozaki
//      Apr./25/2021  Modified by N. Yamaguchi to fix unit conversion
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
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn log10(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn neb_run(
        argv: *mut *mut ::core::ffi::c_char,
        mpi_commWD: MPI_Comm,
        index_images: ::core::ffi::c_int,
        neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
        WhatSpecies_NEB: *mut ::core::ffi::c_int,
        Spe_WhatAtom_NEB: *mut ::core::ffi::c_int,
        SpeName_NEB: *mut *mut ::core::ffi::c_char,
    );
    fn string_tolower(
        buf: *mut ::core::ffi::c_char,
        buf1: *mut ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn Eigen_lapack3(
        a: *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn Make_Comm_Worlds(
        MPI_Current_Comm_WD: MPI_Comm,
        myid0: ::core::ffi::c_int,
        numprocs0: ::core::ffi::c_int,
        Num_Comm_World: ::core::ffi::c_int,
        myworld1: *mut ::core::ffi::c_int,
        MPI_CommWD: *mut MPI_Comm,
        NPROCS1_ID: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS1_WD: *mut ::core::ffi::c_int,
        Comm_World_StartID: *mut ::core::ffi::c_int,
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
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Bcast"]
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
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
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_string2int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        nvals: ::core::ffi::c_int,
        strval: *mut *mut ::core::ffi::c_char,
        ivals: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dgetrf_(
        M: *mut INTEGER,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dgetri_(
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dsysv_(
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        NRHS: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        B: *mut ::core::ffi::c_double,
        LDB: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    ) -> ::core::ffi::c_int;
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
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
pub type EXX_t = EXX_Struct;
pub const SEEK_END: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
pub const YOUSO10: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const MAXBUF: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const Criterion_Max_Step: ::core::ffi::c_double = 0.20f64;

#[no_mangle]
pub unsafe extern "C" fn neb(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) {
    let mut iter: ::core::ffi::c_int = 0;
    let mut index_images: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut myid3: ::core::ffi::c_int = 0;
    let mut numprocs3: ::core::ffi::c_int = 0;
    let mut parallel1_flag: ::core::ffi::c_int = 0;
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut parallel2_flag: ::core::ffi::c_int = 0;
    let mut myworld2: ::core::ffi::c_int = 0;
    let mut myworld3: ::core::ffi::c_int = 0;
    let mut Num_Comm_World2: ::core::ffi::c_int = 0;
    let mut Num_Comm_World3: ::core::ffi::c_int = 0;
    let mut NPROCS_ID2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_ID3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID2: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_WOrld_StartID3: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut fname_original: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname1: [::core::ffi::c_char; 500] = [0; 500];
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut MPI_CommWD2: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut MPI_CommWD3: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut file_neb_utot: [::core::ffi::c_char; 500] = [0; 500];
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut a0time: ::core::ffi::c_double = 0.;
    let mut a1time: ::core::ffi::c_double = 0.;
    let mut f0time: ::core::ffi::c_double = 0.;
    let mut b0time: ::core::ffi::c_double = 0.;
    let mut b1time: ::core::ffi::c_double = 0.;
    let mut c0time: ::core::ffi::c_double = 0.;
    let mut c1time: ::core::ffi::c_double = 0.;
    let mut flatstime: ::core::ffi::c_double = 0.;
    let mut flatetime: ::core::ffi::c_double = 0.;
    let mut sumtime: ::core::ffi::c_double = 0.0f64;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::MPI_COMM_WORLD1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    if argc == 1 as ::core::ffi::c_int {
        'port_c_scope_32056: {
            printf(
                b"\nCould not find an input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if myid == Host_ID {
        'port_c_scope_31995: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Welcome to the NEB extension of OpenMX                \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Copyright (C), 2002-2026, T. Ozaki                    \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" OpenMX comes with ABSOLUTELY NO WARRANTY.             \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is free software, and you are welcome to         \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" redistribute it under the constitution of the GNU-GPL.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    read_input(*argv.offset(1 as ::core::ffi::c_int as isize));
    fnjoint(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::fileXYZ as *mut ::core::ffi::c_char,
    );
    fnjoint(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::fileMD as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut fname_original as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
    );
    if CGlobals::PN > numprocs || CGlobals::PN > CGlobals::NEB_Num_Images {
        'port_c_scope_26775: {
            CGlobals::PN = 0 as ::core::ffi::c_int;
            if myid == Host_ID {
                'port_c_scope_26779: {
                    printf(
                        b"The keyword MD.NEB.Parallel.Number will be ignored if the following conditions are satisfied:\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"MD.NEB.Parallel.Number is equal to or smaller than the number of MPI processes.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"MD.NEB.Parallel.Number is equal to or smaller than the number of MD.NEB.Number.Images.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    if CGlobals::PN == 0 as ::core::ffi::c_int {
        'port_c_scope_11612: {
            if CGlobals::NEB_Num_Images <= numprocs || numprocs == 1 as ::core::ffi::c_int {
                'port_c_scope_23186: {
                    Num_Comm_World1 = CGlobals::NEB_Num_Images;
                    if Num_Comm_World1 <= numprocs {
                        'port_c_scope_26632: {
                            parallel1_flag = 1 as ::core::ffi::c_int;
                            NPROCS_ID1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_World1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            NPROCS_WD1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World1 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_World_StartID1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World1 as size_t),
                            )
                                as *mut ::core::ffi::c_int;
                            MPI_CommWD1 = malloc(
                                (::core::mem::size_of::<MPI_Comm>() as size_t)
                                    .wrapping_mul(Num_Comm_World1 as size_t),
                            ) as *mut MPI_Comm;
                            Make_Comm_Worlds(
                                CGlobals::MPI_COMM_WORLD1,
                                myid,
                                numprocs,
                                Num_Comm_World1,
                                &raw mut myworld1,
                                MPI_CommWD1,
                                NPROCS_ID1,
                                Comm_World1,
                                NPROCS_WD1,
                                Comm_World_StartID1,
                            );
                            MPI_Comm_size(
                                *MPI_CommWD1.offset(myworld1 as isize),
                                &raw mut numprocs1,
                            );
                            MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
                        }
                    } else {
                        'port_c_scope_26633: {
                            parallel1_flag = 0 as ::core::ffi::c_int;
                            myworld1 = 0 as ::core::ffi::c_int;
                        }
                    }
                    Num_Comm_World2 = 2 as ::core::ffi::c_int;
                    if Num_Comm_World2 <= numprocs {
                        'port_c_scope_26502: {
                            parallel2_flag = 1 as ::core::ffi::c_int;
                            NPROCS_ID2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_World2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            NPROCS_WD2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World2 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_World_StartID2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World2 as size_t),
                            )
                                as *mut ::core::ffi::c_int;
                            MPI_CommWD2 = malloc(
                                (::core::mem::size_of::<MPI_Comm>() as size_t)
                                    .wrapping_mul(Num_Comm_World2 as size_t),
                            ) as *mut MPI_Comm;
                            Make_Comm_Worlds(
                                CGlobals::MPI_COMM_WORLD1,
                                myid,
                                numprocs,
                                Num_Comm_World2,
                                &raw mut myworld2,
                                MPI_CommWD2,
                                NPROCS_ID2,
                                Comm_World2,
                                NPROCS_WD2,
                                Comm_World_StartID2,
                            );
                            MPI_Comm_size(
                                *MPI_CommWD2.offset(myworld2 as isize),
                                &raw mut numprocs2,
                            );
                            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
                        }
                    } else {
                        'port_c_scope_26503: {
                            parallel2_flag = 0 as ::core::ffi::c_int;
                            myworld2 = 0 as ::core::ffi::c_int;
                        }
                    }
                    sprintf(
                        &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                        b"%s%s_0_rst/%s.neb.utot\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                    );
                    if CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int && {
                        fp = fopen(
                            &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        !fp.is_null()
                    } {
                        'port_c_scope_25943: {
                            if myid == Host_ID {
                                'port_c_scope_26419: {
                                    fread(
                                        (*(*CGlobals::neb_atom_coordinates
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        1 as size_t,
                                        fp,
                                    );
                                    fread(
                                        (*(*CGlobals::neb_atom_coordinates.offset(
                                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        1 as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Bcast(
                                (*(*CGlobals::neb_atom_coordinates
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                Host_ID,
                                CGlobals::MPI_COMM_WORLD1,
                            );
                            MPI_Bcast(
                                (*(*CGlobals::neb_atom_coordinates.offset(
                                    (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                                ))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                Host_ID,
                                CGlobals::MPI_COMM_WORLD1,
                            );
                            fclose(fp);
                        }
                    } else {
                        'port_c_scope_25944: {
                            generate_input_files(
                                &raw mut fname_original as *mut ::core::ffi::c_char,
                                1 as ::core::ffi::c_int,
                            );
                            if parallel2_flag == 1 as ::core::ffi::c_int {
                                'port_c_scope_26046: {
                                    if myworld2 == 0 as ::core::ffi::c_int {
                                        index_images = 0 as ::core::ffi::c_int;
                                    } else {
                                        index_images =
                                            CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int;
                                    }
                                    sprintf(
                                        &raw mut fname1 as *mut ::core::ffi::c_char,
                                        b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut fname_original as *mut ::core::ffi::c_char,
                                        index_images,
                                    );
                                    let fresh0 =
                                        &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                    *fresh0 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                    neb_run(
                                        argv,
                                        *MPI_CommWD2.offset(myworld2 as isize),
                                        index_images,
                                        CGlobals::neb_atom_coordinates,
                                        CGlobals::WhatSpecies_NEB,
                                        CGlobals::Spe_WhatAtom_NEB,
                                        CGlobals::SpeName_NEB,
                                    );
                                    i = 0 as ::core::ffi::c_int;
                                    po = 0 as ::core::ffi::c_int;
                                    loop {
                                        'port_c_scope_26258: {
                                            if *Comm_World2.offset(i as isize)
                                                == 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_26268: {
                                                    ID0 = i;
                                                    po = 1 as ::core::ffi::c_int;
                                                }
                                            }
                                            i += 1;
                                        }
                                        if !(po == 0 as ::core::ffi::c_int) {
                                            break;
                                        }
                                    }
                                    i = 0 as ::core::ffi::c_int;
                                    po = 0 as ::core::ffi::c_int;
                                    loop {
                                        'port_c_scope_26225: {
                                            if *Comm_World2.offset(i as isize)
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_26235: {
                                                    ID1 = i;
                                                    po = 1 as ::core::ffi::c_int;
                                                }
                                            }
                                            i += 1;
                                        }
                                        if !(po == 0 as ::core::ffi::c_int) {
                                            break;
                                        }
                                    }
                                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                                    'port_c_scope_26146: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= CGlobals::atomnum {
                                            'port_c_scope_26150: {
                                                MPI_Bcast(
                                                    (*(*CGlobals::neb_atom_coordinates
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    20 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID0,
                                                    CGlobals::MPI_COMM_WORLD1,
                                                );
                                                MPI_Bcast(
                                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                                        (CGlobals::NEB_Num_Images
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    20 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID1,
                                                    CGlobals::MPI_COMM_WORLD1,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_26047: {
                                    index_images = 0 as ::core::ffi::c_int;
                                    sprintf(
                                        &raw mut fname1 as *mut ::core::ffi::c_char,
                                        b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut fname_original as *mut ::core::ffi::c_char,
                                        index_images,
                                    );
                                    let fresh1 =
                                        &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                    *fresh1 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                    neb_run(
                                        argv,
                                        CGlobals::MPI_COMM_WORLD1,
                                        index_images,
                                        CGlobals::neb_atom_coordinates,
                                        CGlobals::WhatSpecies_NEB,
                                        CGlobals::Spe_WhatAtom_NEB,
                                        CGlobals::SpeName_NEB,
                                    );
                                    index_images =
                                        CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int;
                                    sprintf(
                                        &raw mut fname1 as *mut ::core::ffi::c_char,
                                        b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut fname_original as *mut ::core::ffi::c_char,
                                        index_images,
                                    );
                                    let fresh2 =
                                        &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                    *fresh2 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                    neb_run(
                                        argv,
                                        CGlobals::MPI_COMM_WORLD1,
                                        index_images,
                                        CGlobals::neb_atom_coordinates,
                                        CGlobals::WhatSpecies_NEB,
                                        CGlobals::Spe_WhatAtom_NEB,
                                        CGlobals::SpeName_NEB,
                                    );
                                }
                            }
                            if myid == Host_ID {
                                'port_c_scope_25949: {
                                    sprintf(
                                        &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                        b"%s%s_0_rst/%s.neb.utot\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                                    );
                                    fp = fopen(
                                        &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if !fp.is_null() {
                                        'port_c_scope_25953: {
                                            fwrite(
                                                (*(*CGlobals::neb_atom_coordinates
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                1 as size_t,
                                                fp,
                                            );
                                            fwrite(
                                                (*(*CGlobals::neb_atom_coordinates.offset(
                                                    (CGlobals::NEB_Num_Images
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                1 as size_t,
                                                fp,
                                            );
                                            fclose(fp);
                                        }
                                    } else {
                                        'port_c_scope_25954: {
                                            printf(
                                                b"Could not open a file %s in neb\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    iter = 1 as ::core::ffi::c_int;
                    CGlobals::MD_Opt_OK = 0 as ::core::ffi::c_int;
                    dtime(&raw mut f0time);
                    loop {
                        'port_c_scope_25323: {
                            if iter == 1 as ::core::ffi::c_int {
                                Generate_Restart_File(
                                    &raw mut fname_original as *mut ::core::ffi::c_char,
                                    CGlobals::neb_atom_coordinates,
                                );
                            }
                            generate_input_files(
                                &raw mut fname_original as *mut ::core::ffi::c_char,
                                iter,
                            );
                            if parallel1_flag == 1 as ::core::ffi::c_int {
                                'port_c_scope_25385: {
                                    sprintf(
                                        &raw mut fname1 as *mut ::core::ffi::c_char,
                                        b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut fname_original as *mut ::core::ffi::c_char,
                                        myworld1 + 1 as ::core::ffi::c_int,
                                    );
                                    let fresh3 =
                                        &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                    *fresh3 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                    dtime(&raw mut flatstime);
                                    neb_run(
                                        argv,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        myworld1 + 1 as ::core::ffi::c_int,
                                        CGlobals::neb_atom_coordinates,
                                        CGlobals::WhatSpecies_NEB,
                                        CGlobals::Spe_WhatAtom_NEB,
                                        CGlobals::SpeName_NEB,
                                    );
                                    dtime(&raw mut flatetime);
                                    sumtime += flatetime - flatstime;
                                    'port_c_scope_25489: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i
                                            <= CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_25810: {
                                                'port_c_scope_25811: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= 3 as ::core::ffi::c_int {
                                                        *(*CGlobals::Tmp_Grid_Origin
                                                            .offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    if myid1 == Host_ID {
                                        'port_c_scope_25752: {
                                            *(*CGlobals::Tmp_Grid_Origin.offset(
                                                (myworld1 + 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset(1 as ::core::ffi::c_int as isize) =
                                                CGlobals::Grid_Origin
                                                    [1 as ::core::ffi::c_int as usize];
                                            *(*CGlobals::Tmp_Grid_Origin.offset(
                                                (myworld1 + 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset(2 as ::core::ffi::c_int as isize) =
                                                CGlobals::Grid_Origin
                                                    [2 as ::core::ffi::c_int as usize];
                                            *(*CGlobals::Tmp_Grid_Origin.offset(
                                                (myworld1 + 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset(3 as ::core::ffi::c_int as isize) =
                                                CGlobals::Grid_Origin
                                                    [3 as ::core::ffi::c_int as usize];
                                        }
                                    }
                                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                                    'port_c_scope_25492: {
                                        p = 1 as ::core::ffi::c_int;
                                        while p <= CGlobals::NEB_Num_Images {
                                            'port_c_scope_25696: {
                                                MPI_Allreduce(
                                                    (*CGlobals::Tmp_Grid_Origin.offset(p as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *const ::core::ffi::c_void,
                                                    (*CGlobals::All_Grid_Origin.offset(p as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    4 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    &raw mut CGlobals::ompi_mpi_op_sum
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Op,
                                                    CGlobals::MPI_COMM_WORLD1,
                                                );
                                            }
                                            p += 1;
                                        }
                                    }
                                    'port_c_scope_25493: {
                                        p = 1 as ::core::ffi::c_int;
                                        while p <= CGlobals::NEB_Num_Images {
                                            'port_c_scope_25643: {
                                                'port_c_scope_25644: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::atomnum {
                                                        'port_c_scope_25648: {
                                                            'port_c_scope_25649: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < 20 as ::core::ffi::c_int {
                                                                    'port_c_scope_25653: {
                                                                        *(*(*CGlobals::tmp_neb_atom_coordinates.offset(p as isize))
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
                                            p += 1;
                                        }
                                    }
                                    if myid1 == Host_ID {
                                        'port_c_scope_25577: {
                                            'port_c_scope_25578: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i <= CGlobals::atomnum {
                                                    'port_c_scope_25582: {
                                                        'port_c_scope_25583: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < 20 as ::core::ffi::c_int {
                                                                'port_c_scope_25587: {
                                                                    *(*(*CGlobals::tmp_neb_atom_coordinates
                                                                        .offset((myworld1 + 1 as ::core::ffi::c_int) as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = *(*(*CGlobals::neb_atom_coordinates
                                                                        .offset((myworld1 + 1 as ::core::ffi::c_int) as isize))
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
                                    }
                                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                                    'port_c_scope_25496: {
                                        p = 1 as ::core::ffi::c_int;
                                        while p <= CGlobals::NEB_Num_Images {
                                            'port_c_scope_25500: {
                                                'port_c_scope_25501: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::atomnum {
                                                        'port_c_scope_25505: {
                                                            MPI_Allreduce(
                                                                (*(*CGlobals::tmp_neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(i as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *const ::core::ffi::c_void,
                                                                (*(*CGlobals::neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(i as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *mut ::core::ffi::c_void,
                                                                20 as ::core::ffi::c_int,
                                                                &raw mut CGlobals::ompi_mpi_double
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Datatype,
                                                                &raw mut CGlobals::ompi_mpi_op_sum
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Op,
                                                                CGlobals::MPI_COMM_WORLD1,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_25386: {
                                    'port_c_scope_25387: {
                                        p = 1 as ::core::ffi::c_int;
                                        while p <= CGlobals::NEB_Num_Images {
                                            'port_c_scope_25391: {
                                                sprintf(
                                                    &raw mut fname1 as *mut ::core::ffi::c_char,
                                                    b"%s_%i\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut fname_original
                                                        as *mut ::core::ffi::c_char,
                                                    p,
                                                );
                                                let fresh4 = &raw mut *argv
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                *fresh4 =
                                                    &raw mut fname1 as *mut ::core::ffi::c_char;
                                                neb_run(
                                                    argv,
                                                    CGlobals::MPI_COMM_WORLD1,
                                                    p,
                                                    CGlobals::neb_atom_coordinates,
                                                    CGlobals::WhatSpecies_NEB,
                                                    CGlobals::Spe_WhatAtom_NEB,
                                                    CGlobals::SpeName_NEB,
                                                );
                                                *(*CGlobals::All_Grid_Origin.offset(p as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [1 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::All_Grid_Origin.offset(p as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [2 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::All_Grid_Origin.offset(p as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [3 as ::core::ffi::c_int as usize];
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                            }
                            MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                            Calc_NEB_Gradients(CGlobals::neb_atom_coordinates);
                            Make_XYZ_File(
                                &raw mut CGlobals::fileXYZ as *mut ::core::ffi::c_char,
                                CGlobals::neb_atom_coordinates,
                            );
                            Make_MD_File(
                                &raw mut CGlobals::fileMD as *mut ::core::ffi::c_char,
                                CGlobals::neb_atom_coordinates,
                            );
                            Update_Coordinates(iter, CGlobals::neb_atom_coordinates);
                            Generate_Restart_File(
                                &raw mut fname_original as *mut ::core::ffi::c_char,
                                CGlobals::neb_atom_coordinates,
                            );
                            iter += 1;
                        }
                        if !(CGlobals::MD_Opt_OK == 0 as ::core::ffi::c_int
                            && iter <= CGlobals::MD_IterNumber)
                        {
                            break;
                        }
                    }
                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                    if Num_Comm_World1 <= numprocs {
                        'port_c_scope_25268: {
                            MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
                            free(MPI_CommWD1 as *mut ::core::ffi::c_void);
                            free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
                            free(NPROCS_WD1 as *mut ::core::ffi::c_void);
                            free(Comm_World1 as *mut ::core::ffi::c_void);
                            free(NPROCS_ID1 as *mut ::core::ffi::c_void);
                        }
                    }
                    if Num_Comm_World2 <= numprocs {
                        'port_c_scope_25217: {
                            MPI_Comm_free(MPI_CommWD2.offset(myworld2 as isize) as *mut MPI_Comm);
                            free(MPI_CommWD2 as *mut ::core::ffi::c_void);
                            free(Comm_World_StartID2 as *mut ::core::ffi::c_void);
                            free(NPROCS_WD2 as *mut ::core::ffi::c_void);
                            free(Comm_World2 as *mut ::core::ffi::c_void);
                            free(NPROCS_ID2 as *mut ::core::ffi::c_void);
                        }
                    }
                    free_arrays();
                    dtime(&raw mut TEtime);
                    printf(
                        b"\nThe calculation was normally finished. (proc=%3d) TIME=%lf (s) flat time=%lf \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        myid,
                        TEtime - TStime,
                        sumtime
                            / (iter - 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                    );
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            } else {
                'port_c_scope_23187: {
                    dtime(&raw mut a0time);
                    let mut syou: ::core::ffi::c_int = 0;
                    let mut amari: ::core::ffi::c_int = 0;
                    let mut g: ::core::ffi::c_int = 0;
                    let mut bb: ::core::ffi::c_int = 0;
                    syou = CGlobals::NEB_Num_Images / numprocs;
                    amari = CGlobals::NEB_Num_Images % numprocs;
                    if amari == 0 as ::core::ffi::c_int {
                        'port_c_scope_25121: {
                            g = syou;
                        }
                    } else {
                        'port_c_scope_25122: {
                            g = syou + 1 as ::core::ffi::c_int;
                        }
                    }
                    Num_Comm_World1 = numprocs;
                    parallel1_flag = 1 as ::core::ffi::c_int;
                    NPROCS_ID1 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    Comm_World1 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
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
                        (::core::mem::size_of::<MPI_Comm>() as size_t)
                            .wrapping_mul(Num_Comm_World1 as size_t),
                    ) as *mut MPI_Comm;
                    Make_Comm_Worlds(
                        CGlobals::MPI_COMM_WORLD1,
                        myid,
                        numprocs,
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
                    Num_Comm_World2 = 2 as ::core::ffi::c_int;
                    if Num_Comm_World2 <= numprocs {
                        'port_c_scope_24893: {
                            parallel2_flag = 1 as ::core::ffi::c_int;
                            NPROCS_ID2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_World2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            NPROCS_WD2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World2 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_World_StartID2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World2 as size_t),
                            )
                                as *mut ::core::ffi::c_int;
                            MPI_CommWD2 = malloc(
                                (::core::mem::size_of::<MPI_Comm>() as size_t)
                                    .wrapping_mul(Num_Comm_World2 as size_t),
                            ) as *mut MPI_Comm;
                            Make_Comm_Worlds(
                                CGlobals::MPI_COMM_WORLD1,
                                myid,
                                numprocs,
                                Num_Comm_World2,
                                &raw mut myworld2,
                                MPI_CommWD2,
                                NPROCS_ID2,
                                Comm_World2,
                                NPROCS_WD2,
                                Comm_World_StartID2,
                            );
                            MPI_Comm_size(
                                *MPI_CommWD2.offset(myworld2 as isize),
                                &raw mut numprocs2,
                            );
                            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
                        }
                    }
                    sprintf(
                        &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                        b"%s%s_0_rst/%s.neb.utot\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                    );
                    if CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int && {
                        fp = fopen(
                            &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        !fp.is_null()
                    } {
                        'port_c_scope_24422: {
                            if myid == Host_ID {
                                'port_c_scope_24810: {
                                    fread(
                                        (*(*CGlobals::neb_atom_coordinates
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        1 as size_t,
                                        fp,
                                    );
                                    fread(
                                        (*(*CGlobals::neb_atom_coordinates.offset(
                                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        1 as size_t,
                                        fp,
                                    );
                                }
                            }
                            MPI_Bcast(
                                (*(*CGlobals::neb_atom_coordinates
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                Host_ID,
                                CGlobals::MPI_COMM_WORLD1,
                            );
                            MPI_Bcast(
                                (*(*CGlobals::neb_atom_coordinates.offset(
                                    (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                                ))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                Host_ID,
                                CGlobals::MPI_COMM_WORLD1,
                            );
                            fclose(fp);
                        }
                    } else {
                        'port_c_scope_24423: {
                            generate_input_files(
                                &raw mut fname_original as *mut ::core::ffi::c_char,
                                1 as ::core::ffi::c_int,
                            );
                            if parallel2_flag == 1 as ::core::ffi::c_int {
                                'port_c_scope_24525: {
                                    if myworld2 == 0 as ::core::ffi::c_int {
                                        index_images = 0 as ::core::ffi::c_int;
                                    } else {
                                        index_images =
                                            CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int;
                                    }
                                    sprintf(
                                        &raw mut fname1 as *mut ::core::ffi::c_char,
                                        b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut fname_original as *mut ::core::ffi::c_char,
                                        index_images,
                                    );
                                    let fresh5 =
                                        &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                    *fresh5 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                    neb_run(
                                        argv,
                                        *MPI_CommWD2.offset(myworld2 as isize),
                                        index_images,
                                        CGlobals::neb_atom_coordinates,
                                        CGlobals::WhatSpecies_NEB,
                                        CGlobals::Spe_WhatAtom_NEB,
                                        CGlobals::SpeName_NEB,
                                    );
                                    i = 0 as ::core::ffi::c_int;
                                    po = 0 as ::core::ffi::c_int;
                                    loop {
                                        'port_c_scope_24649: {
                                            if *Comm_World2.offset(i as isize)
                                                == 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_24659: {
                                                    ID0 = i;
                                                    po = 1 as ::core::ffi::c_int;
                                                }
                                            }
                                            i += 1;
                                        }
                                        if !(po == 0 as ::core::ffi::c_int) {
                                            break;
                                        }
                                    }
                                    i = 0 as ::core::ffi::c_int;
                                    po = 0 as ::core::ffi::c_int;
                                    loop {
                                        'port_c_scope_24616: {
                                            if *Comm_World2.offset(i as isize)
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_24626: {
                                                    ID1 = i;
                                                    po = 1 as ::core::ffi::c_int;
                                                }
                                            }
                                            i += 1;
                                        }
                                        if !(po == 0 as ::core::ffi::c_int) {
                                            break;
                                        }
                                    }
                                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                                    'port_c_scope_24537: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= CGlobals::atomnum {
                                            'port_c_scope_24541: {
                                                MPI_Bcast(
                                                    (*(*CGlobals::neb_atom_coordinates
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    20 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID0,
                                                    CGlobals::MPI_COMM_WORLD1,
                                                );
                                                MPI_Bcast(
                                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                                        (CGlobals::NEB_Num_Images
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    20 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID1,
                                                    CGlobals::MPI_COMM_WORLD1,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                            if myid == Host_ID {
                                'port_c_scope_24428: {
                                    sprintf(
                                        &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                        b"%s%s_0_rst/%s.neb.utot\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                                    );
                                    fp = fopen(
                                        &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if !fp.is_null() {
                                        'port_c_scope_24432: {
                                            fwrite(
                                                (*(*CGlobals::neb_atom_coordinates
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                1 as size_t,
                                                fp,
                                            );
                                            fwrite(
                                                (*(*CGlobals::neb_atom_coordinates.offset(
                                                    (CGlobals::NEB_Num_Images
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                1 as size_t,
                                                fp,
                                            );
                                            fclose(fp);
                                        }
                                    } else {
                                        'port_c_scope_24433: {
                                            printf(
                                                b"Could not open a file %s in neb\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if amari != 0 as ::core::ffi::c_int {
                        'port_c_scope_24304: {
                            Num_Comm_World3 = amari;
                            NPROCS_ID3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_World3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numprocs as size_t),
                            ) as *mut ::core::ffi::c_int;
                            NPROCS_WD3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            Comm_WOrld_StartID3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(Num_Comm_World3 as size_t),
                            )
                                as *mut ::core::ffi::c_int;
                            MPI_CommWD3 = malloc(
                                (::core::mem::size_of::<MPI_Comm>() as size_t)
                                    .wrapping_mul(Num_Comm_World3 as size_t),
                            ) as *mut MPI_Comm;
                            Make_Comm_Worlds(
                                CGlobals::MPI_COMM_WORLD1,
                                myid,
                                numprocs,
                                Num_Comm_World3,
                                &raw mut myworld3,
                                MPI_CommWD3,
                                NPROCS_ID3,
                                Comm_World3,
                                NPROCS_WD3,
                                Comm_WOrld_StartID3,
                            );
                            MPI_Comm_size(
                                *MPI_CommWD3.offset(myworld3 as isize),
                                &raw mut numprocs3,
                            );
                            MPI_Comm_rank(*MPI_CommWD3.offset(myworld3 as isize), &raw mut myid3);
                        }
                    }
                    dtime(&raw mut a1time);
                    iter = 1 as ::core::ffi::c_int;
                    CGlobals::MD_Opt_OK = 0 as ::core::ffi::c_int;
                    dtime(&raw mut b0time);
                    loop {
                        'port_c_scope_23430: {
                            if iter == 1 as ::core::ffi::c_int {
                                Generate_Restart_File(
                                    &raw mut fname_original as *mut ::core::ffi::c_char,
                                    CGlobals::neb_atom_coordinates,
                                );
                            }
                            generate_input_files(
                                &raw mut fname_original as *mut ::core::ffi::c_char,
                                iter,
                            );
                            'port_c_scope_23443: {
                                h = 1 as ::core::ffi::c_int;
                                while h <= g {
                                    'port_c_scope_23886: {
                                        if h == g && g == syou + 1 as ::core::ffi::c_int {
                                            'port_c_scope_24200: {
                                                sprintf(
                                                    &raw mut fname1 as *mut ::core::ffi::c_char,
                                                    b"%s_%i\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut fname_original
                                                        as *mut ::core::ffi::c_char,
                                                    myworld3
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int) * numprocs,
                                                );
                                            }
                                        } else {
                                            'port_c_scope_24201: {
                                                sprintf(
                                                    &raw mut fname1 as *mut ::core::ffi::c_char,
                                                    b"%s_%i\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut fname_original
                                                        as *mut ::core::ffi::c_char,
                                                    myworld1
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int) * numprocs,
                                                );
                                            }
                                        }
                                        let fresh6 =
                                            &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                        *fresh6 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                        if h == g && g == syou + 1 as ::core::ffi::c_int {
                                            'port_c_scope_23897: {
                                                neb_run(
                                                    argv,
                                                    *MPI_CommWD3.offset(myworld3 as isize),
                                                    myworld3
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int) * numprocs,
                                                    CGlobals::neb_atom_coordinates,
                                                    CGlobals::WhatSpecies_NEB,
                                                    CGlobals::Spe_WhatAtom_NEB,
                                                    CGlobals::SpeName_NEB,
                                                );
                                                if myid3 == Host_ID {
                                                    'port_c_scope_24064: {
                                                        *(*CGlobals::Tmp_Grid_Origin.offset(
                                                            (myworld3
                                                                + 1 as ::core::ffi::c_int
                                                                + (h - 1 as ::core::ffi::c_int)
                                                                    * numprocs)
                                                                as isize,
                                                        ))
                                                        .offset(1 as ::core::ffi::c_int as isize) =
                                                            CGlobals::Grid_Origin
                                                                [1 as ::core::ffi::c_int as usize];
                                                        *(*CGlobals::Tmp_Grid_Origin.offset(
                                                            (myworld3
                                                                + 1 as ::core::ffi::c_int
                                                                + (h - 1 as ::core::ffi::c_int)
                                                                    * numprocs)
                                                                as isize,
                                                        ))
                                                        .offset(2 as ::core::ffi::c_int as isize) =
                                                            CGlobals::Grid_Origin
                                                                [2 as ::core::ffi::c_int as usize];
                                                        *(*CGlobals::Tmp_Grid_Origin.offset(
                                                            (myworld3
                                                                + 1 as ::core::ffi::c_int
                                                                + (h - 1 as ::core::ffi::c_int)
                                                                    * numprocs)
                                                                as isize,
                                                        ))
                                                        .offset(3 as ::core::ffi::c_int as isize) =
                                                            CGlobals::Grid_Origin
                                                                [3 as ::core::ffi::c_int as usize];
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_23898: {
                                                neb_run(
                                                    argv,
                                                    *MPI_CommWD1.offset(myworld1 as isize),
                                                    myworld1
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int) * numprocs,
                                                    CGlobals::neb_atom_coordinates,
                                                    CGlobals::WhatSpecies_NEB,
                                                    CGlobals::Spe_WhatAtom_NEB,
                                                    CGlobals::SpeName_NEB,
                                                );
                                                if h == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_23986: {
                                                        'port_c_scope_23987: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i
                                                                <= CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_23991: {
                                                                    'port_c_scope_23992: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j <= 3
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            *(*CGlobals::Tmp_Grid_Origin
                                                                                .offset(
                                                                                    i as isize,
                                                                                ))
                                                                            .offset(j as isize) =
                                                                                0.0f64;
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                                if myid1 == Host_ID {
                                                    'port_c_scope_23903: {
                                                        *(*CGlobals::Tmp_Grid_Origin.offset(
                                                            (myworld1
                                                                + 1 as ::core::ffi::c_int
                                                                + (h - 1 as ::core::ffi::c_int)
                                                                    * numprocs)
                                                                as isize,
                                                        ))
                                                        .offset(1 as ::core::ffi::c_int as isize) =
                                                            CGlobals::Grid_Origin
                                                                [1 as ::core::ffi::c_int as usize];
                                                        *(*CGlobals::Tmp_Grid_Origin.offset(
                                                            (myworld1
                                                                + 1 as ::core::ffi::c_int
                                                                + (h - 1 as ::core::ffi::c_int)
                                                                    * numprocs)
                                                                as isize,
                                                        ))
                                                        .offset(2 as ::core::ffi::c_int as isize) =
                                                            CGlobals::Grid_Origin
                                                                [2 as ::core::ffi::c_int as usize];
                                                        *(*CGlobals::Tmp_Grid_Origin.offset(
                                                            (myworld1
                                                                + 1 as ::core::ffi::c_int
                                                                + (h - 1 as ::core::ffi::c_int)
                                                                    * numprocs)
                                                                as isize,
                                                        ))
                                                        .offset(3 as ::core::ffi::c_int as isize) =
                                                            CGlobals::Grid_Origin
                                                                [3 as ::core::ffi::c_int as usize];
                                                    }
                                                }
                                            }
                                        }
                                        MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                                    }
                                    h += 1;
                                }
                            }
                            MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                            'port_c_scope_23445: {
                                p = 1 as ::core::ffi::c_int;
                                while p <= CGlobals::NEB_Num_Images {
                                    'port_c_scope_23828: {
                                        MPI_Allreduce(
                                            (*CGlobals::Tmp_Grid_Origin.offset(p as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            (*CGlobals::All_Grid_Origin.offset(p as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            4 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            &raw mut CGlobals::ompi_mpi_op_sum
                                                as *mut ::core::ffi::c_void
                                                as MPI_Op,
                                            CGlobals::MPI_COMM_WORLD1,
                                        );
                                    }
                                    p += 1;
                                }
                            }
                            'port_c_scope_23446: {
                                p = 1 as ::core::ffi::c_int;
                                while p <= CGlobals::NEB_Num_Images {
                                    'port_c_scope_23775: {
                                        'port_c_scope_23776: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i <= CGlobals::atomnum {
                                                'port_c_scope_23780: {
                                                    'port_c_scope_23781: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < 20 as ::core::ffi::c_int {
                                                            'port_c_scope_23785: {
                                                                *(*(*CGlobals::tmp_neb_atom_coordinates
                                                                    .offset(p as isize))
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
                                    p += 1;
                                }
                            }
                            'port_c_scope_23447: {
                                h = 1 as ::core::ffi::c_int;
                                while h <= g {
                                    'port_c_scope_23579: {
                                        if h == g && g == syou + 1 as ::core::ffi::c_int {
                                            'port_c_scope_23582: {
                                                if myid3 == Host_ID {
                                                    'port_c_scope_23669: {
                                                        'port_c_scope_23670: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i <= CGlobals::atomnum {
                                                                'port_c_scope_23674: {
                                                                    'port_c_scope_23675: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < 20
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_23679: {
                                                                                *(*(*CGlobals::tmp_neb_atom_coordinates
                                                                                    .offset(
                                                                                        (myworld3 + 1 as ::core::ffi::c_int
                                                                                            + (h - 1 as ::core::ffi::c_int) * numprocs) as isize,
                                                                                    ))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = *(*(*CGlobals::neb_atom_coordinates
                                                                                    .offset(
                                                                                        (myworld3 + 1 as ::core::ffi::c_int
                                                                                            + (h - 1 as ::core::ffi::c_int) * numprocs) as isize,
                                                                                    ))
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
                                                }
                                            }
                                        } else {
                                            'port_c_scope_23583: {
                                                if myid1 == Host_ID {
                                                    'port_c_scope_23586: {
                                                        'port_c_scope_23587: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i <= CGlobals::atomnum {
                                                                'port_c_scope_23591: {
                                                                    'port_c_scope_23592: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < 20
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_23596: {
                                                                                *(*(*CGlobals::tmp_neb_atom_coordinates
                                                                                    .offset(
                                                                                        (myworld1 + 1 as ::core::ffi::c_int
                                                                                            + (h - 1 as ::core::ffi::c_int) * numprocs) as isize,
                                                                                    ))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = *(*(*CGlobals::neb_atom_coordinates
                                                                                    .offset(
                                                                                        (myworld1 + 1 as ::core::ffi::c_int
                                                                                            + (h - 1 as ::core::ffi::c_int) * numprocs) as isize,
                                                                                    ))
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
                                                }
                                            }
                                        }
                                    }
                                    h += 1;
                                }
                            }
                            MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                            'port_c_scope_23449: {
                                p = 1 as ::core::ffi::c_int;
                                while p <= CGlobals::NEB_Num_Images {
                                    'port_c_scope_23500: {
                                        'port_c_scope_23501: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i <= CGlobals::atomnum {
                                                'port_c_scope_23505: {
                                                    MPI_Allreduce(
                                                        (*(*CGlobals::tmp_neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double
                                                            as *const ::core::ffi::c_void,
                                                        (*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double
                                                            as *mut ::core::ffi::c_void,
                                                        20 as ::core::ffi::c_int,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        &raw mut CGlobals::ompi_mpi_op_sum
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Op,
                                                        CGlobals::MPI_COMM_WORLD1,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                            MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                            Calc_NEB_Gradients(CGlobals::neb_atom_coordinates);
                            Make_XYZ_File(
                                &raw mut CGlobals::fileXYZ as *mut ::core::ffi::c_char,
                                CGlobals::neb_atom_coordinates,
                            );
                            Make_MD_File(
                                &raw mut CGlobals::fileMD as *mut ::core::ffi::c_char,
                                CGlobals::neb_atom_coordinates,
                            );
                            Update_Coordinates(iter, CGlobals::neb_atom_coordinates);
                            Generate_Restart_File(
                                &raw mut fname_original as *mut ::core::ffi::c_char,
                                CGlobals::neb_atom_coordinates,
                            );
                            iter += 1;
                        }
                        if !(CGlobals::MD_Opt_OK == 0 as ::core::ffi::c_int
                            && iter <= CGlobals::MD_IterNumber)
                        {
                            break;
                        }
                    }
                    dtime(&raw mut b1time);
                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                    dtime(&raw mut c0time);
                    if Num_Comm_World1 <= numprocs {
                        MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
                    }
                    free(MPI_CommWD1 as *mut ::core::ffi::c_void);
                    free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
                    free(NPROCS_WD1 as *mut ::core::ffi::c_void);
                    free(Comm_World1 as *mut ::core::ffi::c_void);
                    free(NPROCS_ID1 as *mut ::core::ffi::c_void);
                    if Num_Comm_World2 <= numprocs {
                        MPI_Comm_free(MPI_CommWD2.offset(myworld2 as isize) as *mut MPI_Comm);
                    }
                    free(MPI_CommWD2 as *mut ::core::ffi::c_void);
                    free(Comm_World_StartID2 as *mut ::core::ffi::c_void);
                    free(NPROCS_WD2 as *mut ::core::ffi::c_void);
                    free(Comm_World2 as *mut ::core::ffi::c_void);
                    free(NPROCS_ID2 as *mut ::core::ffi::c_void);
                    if amari != 0 as ::core::ffi::c_int {
                        'port_c_scope_23269: {
                            if Num_Comm_World3 <= numprocs {
                                MPI_Comm_free(
                                    MPI_CommWD3.offset(myworld3 as isize) as *mut MPI_Comm
                                );
                            }
                            free(MPI_CommWD3 as *mut ::core::ffi::c_void);
                            free(Comm_WOrld_StartID3 as *mut ::core::ffi::c_void);
                            free(NPROCS_WD3 as *mut ::core::ffi::c_void);
                            free(Comm_World3 as *mut ::core::ffi::c_void);
                            free(NPROCS_ID3 as *mut ::core::ffi::c_void);
                        }
                    }
                    free_arrays();
                    dtime(&raw mut c1time);
                    dtime(&raw mut TEtime);
                    printf(
                        b"\nThe calculation was normally finished. (proc=%3d) TIME=%lf (s)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        myid,
                        TEtime - TStime,
                    );
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    } else {
        'port_c_scope_11613: {
            dtime(&raw mut a0time);
            let mut syou: ::core::ffi::c_int = 0;
            let mut amari: ::core::ffi::c_int = 0;
            let mut g: ::core::ffi::c_int = 0;
            let mut bb: ::core::ffi::c_int = 0;
            syou = CGlobals::NEB_Num_Images / CGlobals::PN;
            amari = CGlobals::NEB_Num_Images % CGlobals::PN;
            if amari == 0 as ::core::ffi::c_int {
                g = syou;
            } else {
                g = syou + 1 as ::core::ffi::c_int;
            }
            Num_Comm_World1 = CGlobals::PN;
            if CGlobals::PN > numprocs {
                'port_c_scope_23117: {
                    if myid == Host_ID {
                        printf(
                            b"PN is larger than the number of MPI processes.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            parallel1_flag = 1 as ::core::ffi::c_int;
            NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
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
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::MPI_COMM_WORLD1,
                myid,
                numprocs,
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
            Num_Comm_World2 = 2 as ::core::ffi::c_int;
            if Num_Comm_World2 <= numprocs {
                'port_c_scope_22879: {
                    parallel2_flag = 1 as ::core::ffi::c_int;
                    NPROCS_ID2 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    Comm_World2 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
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
                        (::core::mem::size_of::<MPI_Comm>() as size_t)
                            .wrapping_mul(Num_Comm_World2 as size_t),
                    ) as *mut MPI_Comm;
                    Make_Comm_Worlds(
                        CGlobals::MPI_COMM_WORLD1,
                        myid,
                        numprocs,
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
                }
            } else {
                'port_c_scope_22880: {
                    parallel2_flag = 0 as ::core::ffi::c_int;
                    myworld2 = 0 as ::core::ffi::c_int;
                }
            }
            sprintf(
                &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                b"%s%s_0_rst/%s.neb.utot\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
            );
            if CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int && {
                fp = fopen(
                    &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                    b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                !fp.is_null()
            } {
                'port_c_scope_22331: {
                    if myid == Host_ID {
                        'port_c_scope_22795: {
                            fread(
                                (*(*CGlobals::neb_atom_coordinates
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                1 as size_t,
                                fp,
                            );
                            fread(
                                (*(*CGlobals::neb_atom_coordinates.offset(
                                    (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                                ))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                1 as size_t,
                                fp,
                            );
                        }
                    }
                    MPI_Bcast(
                        (*(*CGlobals::neb_atom_coordinates
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        Host_ID,
                        CGlobals::MPI_COMM_WORLD1,
                    );
                    MPI_Bcast(
                        (*(*CGlobals::neb_atom_coordinates
                            .offset((CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        Host_ID,
                        CGlobals::MPI_COMM_WORLD1,
                    );
                    fclose(fp);
                }
            } else {
                'port_c_scope_22332: {
                    generate_input_files(
                        &raw mut fname_original as *mut ::core::ffi::c_char,
                        1 as ::core::ffi::c_int,
                    );
                    if CGlobals::PN == 1 as ::core::ffi::c_int {
                        'port_c_scope_22438: {
                            'port_c_scope_22655: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= 1 as ::core::ffi::c_int {
                                    'port_c_scope_22659: {
                                        if i == 0 as ::core::ffi::c_int {
                                            index_images = 0 as ::core::ffi::c_int;
                                        } else {
                                            index_images =
                                                CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int;
                                        }
                                        sprintf(
                                            &raw mut fname1 as *mut ::core::ffi::c_char,
                                            b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut fname_original as *mut ::core::ffi::c_char,
                                            index_images,
                                        );
                                        let fresh7 =
                                            &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                        *fresh7 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                        neb_run(
                                            argv,
                                            CGlobals::MPI_COMM_WORLD1,
                                            index_images,
                                            CGlobals::neb_atom_coordinates,
                                            CGlobals::WhatSpecies_NEB,
                                            CGlobals::Spe_WhatAtom_NEB,
                                            CGlobals::SpeName_NEB,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                        }
                    } else {
                        'port_c_scope_22439: {
                            if myworld2 == 0 as ::core::ffi::c_int {
                                index_images = 0 as ::core::ffi::c_int;
                            } else {
                                index_images = CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int;
                            }
                            sprintf(
                                &raw mut fname1 as *mut ::core::ffi::c_char,
                                b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut fname_original as *mut ::core::ffi::c_char,
                                index_images,
                            );
                            let fresh8 = &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                            *fresh8 = &raw mut fname1 as *mut ::core::ffi::c_char;
                            neb_run(
                                argv,
                                *MPI_CommWD2.offset(myworld2 as isize),
                                index_images,
                                CGlobals::neb_atom_coordinates,
                                CGlobals::WhatSpecies_NEB,
                                CGlobals::Spe_WhatAtom_NEB,
                                CGlobals::SpeName_NEB,
                            );
                            i = 0 as ::core::ffi::c_int;
                            po = 0 as ::core::ffi::c_int;
                            loop {
                                'port_c_scope_22567: {
                                    if *Comm_World2.offset(i as isize) == 0 as ::core::ffi::c_int {
                                        'port_c_scope_22577: {
                                            ID0 = i;
                                            po = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                    i += 1;
                                }
                                if !(po == 0 as ::core::ffi::c_int) {
                                    break;
                                }
                            }
                            i = 0 as ::core::ffi::c_int;
                            po = 0 as ::core::ffi::c_int;
                            loop {
                                'port_c_scope_22533: {
                                    if *Comm_World2.offset(i as isize) == 1 as ::core::ffi::c_int {
                                        'port_c_scope_22544: {
                                            ID1 = i;
                                            po = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                    i += 1;
                                }
                                if !(po == 0 as ::core::ffi::c_int) {
                                    break;
                                }
                            }
                            MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                            'port_c_scope_22451: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= CGlobals::atomnum {
                                    'port_c_scope_22455: {
                                        MPI_Bcast(
                                            (*(*CGlobals::neb_atom_coordinates
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            20 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID0,
                                            CGlobals::MPI_COMM_WORLD1,
                                        );
                                        MPI_Bcast(
                                            (*(*CGlobals::neb_atom_coordinates.offset(
                                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .offset(i as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            20 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID1,
                                            CGlobals::MPI_COMM_WORLD1,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    if myid == Host_ID {
                        'port_c_scope_22337: {
                            sprintf(
                                &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                b"%s%s_0_rst/%s.neb.utot\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
                            );
                            fp = fopen(
                                &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut FILE;
                            if !fp.is_null() {
                                'port_c_scope_22341: {
                                    fwrite(
                                        (*(*CGlobals::neb_atom_coordinates
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        1 as size_t,
                                        fp,
                                    );
                                    fwrite(
                                        (*(*CGlobals::neb_atom_coordinates.offset(
                                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        1 as size_t,
                                        fp,
                                    );
                                    fclose(fp);
                                }
                            } else {
                                'port_c_scope_22342: {
                                    printf(
                                        b"Could not open a file %s in neb\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut file_neb_utot as *mut ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            if amari != 0 as ::core::ffi::c_int {
                'port_c_scope_22198: {
                    Num_Comm_World3 = amari;
                    NPROCS_ID3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    Comm_World3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    NPROCS_WD3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(Num_Comm_World3 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    Comm_WOrld_StartID3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(Num_Comm_World3 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    MPI_CommWD3 = malloc(
                        (::core::mem::size_of::<MPI_Comm>() as size_t)
                            .wrapping_mul(Num_Comm_World3 as size_t),
                    ) as *mut MPI_Comm;
                    Make_Comm_Worlds(
                        CGlobals::MPI_COMM_WORLD1,
                        myid,
                        numprocs,
                        Num_Comm_World3,
                        &raw mut myworld3,
                        MPI_CommWD3,
                        NPROCS_ID3,
                        Comm_World3,
                        NPROCS_WD3,
                        Comm_WOrld_StartID3,
                    );
                    MPI_Comm_size(*MPI_CommWD3.offset(myworld3 as isize), &raw mut numprocs3);
                    MPI_Comm_rank(*MPI_CommWD3.offset(myworld3 as isize), &raw mut myid3);
                }
            }
            dtime(&raw mut a1time);
            iter = 1 as ::core::ffi::c_int;
            CGlobals::MD_Opt_OK = 0 as ::core::ffi::c_int;
            dtime(&raw mut b0time);
            loop {
                'port_c_scope_12540: {
                    if iter == 1 as ::core::ffi::c_int {
                        Generate_Restart_File(
                            &raw mut fname_original as *mut ::core::ffi::c_char,
                            CGlobals::neb_atom_coordinates,
                        );
                    }
                    generate_input_files(&raw mut fname_original as *mut ::core::ffi::c_char, iter);
                    'port_c_scope_12554: {
                        h = 1 as ::core::ffi::c_int;
                        while h <= g {
                            'port_c_scope_20552: {
                                if h == g && g == syou + 1 as ::core::ffi::c_int {
                                    'port_c_scope_20877: {
                                        sprintf(
                                            &raw mut fname1 as *mut ::core::ffi::c_char,
                                            b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut fname_original as *mut ::core::ffi::c_char,
                                            myworld3
                                                + 1 as ::core::ffi::c_int
                                                + (h - 1 as ::core::ffi::c_int) * CGlobals::PN,
                                        );
                                    }
                                } else {
                                    'port_c_scope_20878: {
                                        sprintf(
                                            &raw mut fname1 as *mut ::core::ffi::c_char,
                                            b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut fname_original as *mut ::core::ffi::c_char,
                                            myworld1
                                                + 1 as ::core::ffi::c_int
                                                + (h - 1 as ::core::ffi::c_int) * CGlobals::PN,
                                        );
                                    }
                                }
                                let fresh9 =
                                    &raw mut *argv.offset(1 as ::core::ffi::c_int as isize);
                                *fresh9 = &raw mut fname1 as *mut ::core::ffi::c_char;
                                if h == g && g == syou + 1 as ::core::ffi::c_int {
                                    'port_c_scope_20563: {
                                        neb_run(
                                            argv,
                                            *MPI_CommWD3.offset(myworld3 as isize),
                                            myworld3
                                                + 1 as ::core::ffi::c_int
                                                + (h - 1 as ::core::ffi::c_int) * CGlobals::PN,
                                            CGlobals::neb_atom_coordinates,
                                            CGlobals::WhatSpecies_NEB,
                                            CGlobals::Spe_WhatAtom_NEB,
                                            CGlobals::SpeName_NEB,
                                        );
                                        if myid3 == Host_ID {
                                            'port_c_scope_20741: {
                                                *(*CGlobals::Tmp_Grid_Origin.offset(
                                                    (myworld3
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int)
                                                            * CGlobals::PN)
                                                        as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [1 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::Tmp_Grid_Origin.offset(
                                                    (myworld3
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int)
                                                            * CGlobals::PN)
                                                        as isize,
                                                ))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [2 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::Tmp_Grid_Origin.offset(
                                                    (myworld3
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int)
                                                            * CGlobals::PN)
                                                        as isize,
                                                ))
                                                .offset(3 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [3 as ::core::ffi::c_int as usize];
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_20564: {
                                        neb_run(
                                            argv,
                                            *MPI_CommWD1.offset(myworld1 as isize),
                                            myworld1
                                                + 1 as ::core::ffi::c_int
                                                + (h - 1 as ::core::ffi::c_int) * CGlobals::PN,
                                            CGlobals::neb_atom_coordinates,
                                            CGlobals::WhatSpecies_NEB,
                                            CGlobals::Spe_WhatAtom_NEB,
                                            CGlobals::SpeName_NEB,
                                        );
                                        if h == 1 as ::core::ffi::c_int {
                                            'port_c_scope_20652: {
                                                'port_c_scope_20653: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i
                                                        <= CGlobals::NEB_Num_Images
                                                            + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_20657: {
                                                            'port_c_scope_20658: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j <= 3 as ::core::ffi::c_int {
                                                                    *(*CGlobals::Tmp_Grid_Origin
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
                                        }
                                        if myid1 == Host_ID {
                                            'port_c_scope_20569: {
                                                *(*CGlobals::Tmp_Grid_Origin.offset(
                                                    (myworld1
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int)
                                                            * CGlobals::PN)
                                                        as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [1 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::Tmp_Grid_Origin.offset(
                                                    (myworld1
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int)
                                                            * CGlobals::PN)
                                                        as isize,
                                                ))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [2 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::Tmp_Grid_Origin.offset(
                                                    (myworld1
                                                        + 1 as ::core::ffi::c_int
                                                        + (h - 1 as ::core::ffi::c_int)
                                                            * CGlobals::PN)
                                                        as isize,
                                                ))
                                                .offset(3 as ::core::ffi::c_int as isize) =
                                                    CGlobals::Grid_Origin
                                                        [3 as ::core::ffi::c_int as usize];
                                            }
                                        }
                                    }
                                }
                                MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                            }
                            h += 1;
                        }
                    }
                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                    'port_c_scope_12556: {
                        p = 1 as ::core::ffi::c_int;
                        while p <= CGlobals::NEB_Num_Images {
                            'port_c_scope_20494: {
                                MPI_Allreduce(
                                    (*CGlobals::Tmp_Grid_Origin.offset(p as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    (*CGlobals::All_Grid_Origin.offset(p as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    4 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                        as MPI_Op,
                                    CGlobals::MPI_COMM_WORLD1,
                                );
                            }
                            p += 1;
                        }
                    }
                    'port_c_scope_12557: {
                        p = 1 as ::core::ffi::c_int;
                        while p <= CGlobals::NEB_Num_Images {
                            'port_c_scope_20441: {
                                'port_c_scope_20442: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i <= CGlobals::atomnum {
                                        'port_c_scope_20446: {
                                            'port_c_scope_20447: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < 20 as ::core::ffi::c_int {
                                                    'port_c_scope_20451: {
                                                        *(*(*CGlobals::tmp_neb_atom_coordinates
                                                            .offset(p as isize))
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
                            p += 1;
                        }
                    }
                    'port_c_scope_12558: {
                        h = 1 as ::core::ffi::c_int;
                        while h <= g {
                            'port_c_scope_20240: {
                                if h == g && g == syou + 1 as ::core::ffi::c_int {
                                    'port_c_scope_20243: {
                                        if myid3 == Host_ID {
                                            'port_c_scope_20334: {
                                                'port_c_scope_20335: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::atomnum {
                                                        'port_c_scope_20339: {
                                                            'port_c_scope_20340: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < 20 as ::core::ffi::c_int {
                                                                    'port_c_scope_20344: {
                                                                        *(*(*CGlobals::tmp_neb_atom_coordinates
                                                                            .offset(
                                                                                (myworld3 + 1 as ::core::ffi::c_int
                                                                                    + (h - 1 as ::core::ffi::c_int) * CGlobals::PN) as isize,
                                                                            ))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*CGlobals::neb_atom_coordinates
                                                                            .offset(
                                                                                (myworld3 + 1 as ::core::ffi::c_int
                                                                                    + (h - 1 as ::core::ffi::c_int) * CGlobals::PN) as isize,
                                                                            ))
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
                                        }
                                    }
                                } else {
                                    'port_c_scope_20244: {
                                        if myid1 == Host_ID {
                                            'port_c_scope_20247: {
                                                'port_c_scope_20248: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::atomnum {
                                                        'port_c_scope_20252: {
                                                            'port_c_scope_20253: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < 20 as ::core::ffi::c_int {
                                                                    'port_c_scope_20257: {
                                                                        *(*(*CGlobals::tmp_neb_atom_coordinates
                                                                            .offset(
                                                                                (myworld1 + 1 as ::core::ffi::c_int
                                                                                    + (h - 1 as ::core::ffi::c_int) * CGlobals::PN) as isize,
                                                                            ))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*CGlobals::neb_atom_coordinates
                                                                            .offset(
                                                                                (myworld1 + 1 as ::core::ffi::c_int
                                                                                    + (h - 1 as ::core::ffi::c_int) * CGlobals::PN) as isize,
                                                                            ))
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
                                        }
                                    }
                                }
                            }
                            h += 1;
                        }
                    }
                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                    'port_c_scope_12560: {
                        p = 1 as ::core::ffi::c_int;
                        while p <= CGlobals::NEB_Num_Images {
                            'port_c_scope_20153: {
                                'port_c_scope_20154: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i <= CGlobals::atomnum {
                                        'port_c_scope_20158: {
                                            MPI_Allreduce(
                                                (*(*CGlobals::tmp_neb_atom_coordinates
                                                    .offset(p as isize))
                                                .offset(i as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                (*(*CGlobals::neb_atom_coordinates
                                                    .offset(p as isize))
                                                .offset(i as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                20 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                &raw mut CGlobals::ompi_mpi_op_sum
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Op,
                                                CGlobals::MPI_COMM_WORLD1,
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            p += 1;
                        }
                    }
                    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
                    Calc_NEB_Gradients(CGlobals::neb_atom_coordinates);
                    Make_XYZ_File(
                        &raw mut CGlobals::fileXYZ as *mut ::core::ffi::c_char,
                        CGlobals::neb_atom_coordinates,
                    );
                    Make_MD_File(
                        &raw mut CGlobals::fileMD as *mut ::core::ffi::c_char,
                        CGlobals::neb_atom_coordinates,
                    );
                    Update_Coordinates(iter, CGlobals::neb_atom_coordinates);
                    Generate_Restart_File(
                        &raw mut fname_original as *mut ::core::ffi::c_char,
                        CGlobals::neb_atom_coordinates,
                    );
                    iter += 1;
                }
                if !(CGlobals::MD_Opt_OK == 0 as ::core::ffi::c_int
                    && iter <= CGlobals::MD_IterNumber)
                {
                    break;
                }
            }
            dtime(&raw mut b1time);
            MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
            dtime(&raw mut c0time);
            if Num_Comm_World1 <= numprocs {
                MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
            }
            free(MPI_CommWD1 as *mut ::core::ffi::c_void);
            free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(Comm_World1 as *mut ::core::ffi::c_void);
            free(NPROCS_ID1 as *mut ::core::ffi::c_void);
            if Num_Comm_World2 <= numprocs {
                MPI_Comm_free(MPI_CommWD2.offset(myworld2 as isize) as *mut MPI_Comm);
            }
            free(MPI_CommWD2 as *mut ::core::ffi::c_void);
            free(Comm_World_StartID2 as *mut ::core::ffi::c_void);
            free(NPROCS_WD2 as *mut ::core::ffi::c_void);
            free(Comm_World2 as *mut ::core::ffi::c_void);
            free(NPROCS_ID2 as *mut ::core::ffi::c_void);
            if amari != 0 as ::core::ffi::c_int {
                'port_c_scope_12353: {
                    if Num_Comm_World3 <= numprocs {
                        MPI_Comm_free(MPI_CommWD3.offset(myworld3 as isize) as *mut MPI_Comm);
                    }
                    free(MPI_CommWD3 as *mut ::core::ffi::c_void);
                    free(Comm_WOrld_StartID3 as *mut ::core::ffi::c_void);
                    free(NPROCS_WD3 as *mut ::core::ffi::c_void);
                    free(Comm_World3 as *mut ::core::ffi::c_void);
                    free(NPROCS_ID3 as *mut ::core::ffi::c_void);
                }
            }
            free_arrays();
            dtime(&raw mut c1time);
            dtime(&raw mut TEtime);
            printf(
                b"\nThe calculation was normally finished. (proc=%3d) TIME=%lf (s)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                TEtime - TStime,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn Generate_Restart_File(
    mut fname_original: *mut ::core::ffi::c_char,
    mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut restart_flag: ::core::ffi::c_int = 0;
    let mut unit_flag: ::core::ffi::c_int = 0;
    let mut c1: ::core::ffi::c_double = 0.;
    let mut c2: ::core::ffi::c_double = 0.;
    let mut c3: ::core::ffi::c_double = 0.;
    let mut tmpxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut st: [::core::ffi::c_char; 800] = [0; 800];
    let mut st1: [::core::ffi::c_char; 800] = [0; 800];
    let mut rm_operate: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname1: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname2: [::core::ffi::c_char; 500] = [0; 500];
    let mut keyword: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut tp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::MPI_COMM_WORLD1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_12604: {
            restart_flag = 0 as ::core::ffi::c_int;
            unit_flag = 0 as ::core::ffi::c_int;
            sprintf(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"%s#\0" as *const u8 as *const ::core::ffi::c_char,
                fname_original,
            );
            fp1 = fopen(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fseek(fp1, 0 as ::core::ffi::c_long, SEEK_END);
            fp2 = fopen(
                fname_original as *const ::core::ffi::c_char,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp2.is_null() {
                'port_c_scope_13329: {
                    while !fgets(
                        &raw mut st as *mut ::core::ffi::c_char,
                        800 as ::core::ffi::c_int,
                        fp2,
                    )
                    .is_null()
                    {
                        'port_c_scope_13338: {
                            string_tolower(
                                &raw mut st as *mut ::core::ffi::c_char,
                                &raw mut st1 as *mut ::core::ffi::c_char,
                            );
                            if strncmp(
                                &raw mut st1 as *mut ::core::ffi::c_char,
                                b"<atoms.speciesandcoordinates\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                28 as size_t,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_13342: {
                                    fprintf(
                                        fp1,
                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut st as *mut ::core::ffi::c_char,
                                    );
                                    'port_c_scope_14070: {
                                        i = 1 as ::core::ffi::c_int;
                                        while i <= CGlobals::atomnum {
                                            'port_c_scope_14074: {
                                                fgets(
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                    800 as ::core::ffi::c_int,
                                                    fp2,
                                                );
                                                string_tolower(
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                    &raw mut st1 as *mut ::core::ffi::c_char,
                                                );
                                                tp = strtok(
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                    b" \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                if !tp.is_null() {
                                                    fprintf(
                                                        fp1,
                                                        b"%4s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        tp,
                                                    );
                                                }
                                                tp = strtok(
                                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                    b" \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                if !tp.is_null() {
                                                    fprintf(
                                                        fp1,
                                                        b" %4s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        tp,
                                                    );
                                                }
                                                if CGlobals::coordinates_unit
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_14122: {
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) * BohrR,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ) * BohrR,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ) * BohrR,
                                                        );
                                                    }
                                                } else if CGlobals::coordinates_unit
                                                    == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_14125: {
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ),
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ),
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ),
                                                        );
                                                    }
                                                } else if CGlobals::coordinates_unit
                                                    == 2 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_14128: {
                                                        tmpxyz[1 as ::core::ffi::c_int as usize] =
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) - CGlobals::Grid_Origin
                                                                [1 as ::core::ffi::c_int as usize];
                                                        tmpxyz[2 as ::core::ffi::c_int as usize] =
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ) - CGlobals::Grid_Origin
                                                                [2 as ::core::ffi::c_int as usize];
                                                        tmpxyz[3 as ::core::ffi::c_int as usize] =
                                                            *(*(*neb_atom_coordinates.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ) - CGlobals::Grid_Origin
                                                                [3 as ::core::ffi::c_int as usize];
                                                        c1 = Dot_Product(
                                                            &raw mut tmpxyz
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut *(&raw mut CGlobals::rtv
                                                                as *mut [::core::ffi::c_double; 4])
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                as *mut ::core::ffi::c_double,
                                                        ) * 0.5f64
                                                            / PI;
                                                        c2 = Dot_Product(
                                                            &raw mut tmpxyz
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut *(&raw mut CGlobals::rtv
                                                                as *mut [::core::ffi::c_double; 4])
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                as *mut ::core::ffi::c_double,
                                                        ) * 0.5f64
                                                            / PI;
                                                        c3 = Dot_Product(
                                                            &raw mut tmpxyz
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut *(&raw mut CGlobals::rtv
                                                                as *mut [::core::ffi::c_double; 4])
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                as *mut ::core::ffi::c_double,
                                                        ) * 0.5f64
                                                            / PI;
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            c1,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            c2,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            c3,
                                                        );
                                                    }
                                                }
                                                while !tp.is_null() {
                                                    'port_c_scope_14084: {
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        if !tp.is_null() {
                                                            fprintf(
                                                                fp1,
                                                                b"     %s\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                tp,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            } else if strncmp(
                                &raw mut st1 as *mut ::core::ffi::c_char,
                                b"<neb.atoms.speciesandcoordinates\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                32 as size_t,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_13345: {
                                    fprintf(
                                        fp1,
                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut st as *mut ::core::ffi::c_char,
                                    );
                                    'port_c_scope_13489: {
                                        i = 1 as ::core::ffi::c_int;
                                        while i <= CGlobals::atomnum {
                                            'port_c_scope_13493: {
                                                fgets(
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                    800 as ::core::ffi::c_int,
                                                    fp2,
                                                );
                                                string_tolower(
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                    &raw mut st1 as *mut ::core::ffi::c_char,
                                                );
                                                tp = strtok(
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                    b" \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                if !tp.is_null() {
                                                    fprintf(
                                                        fp1,
                                                        b"%4s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        tp,
                                                    );
                                                }
                                                tp = strtok(
                                                    ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                    b" \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                if !tp.is_null() {
                                                    fprintf(
                                                        fp1,
                                                        b" %4s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        tp,
                                                    );
                                                }
                                                if CGlobals::coordinates_unit
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13541: {
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) * BohrR,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ) * BohrR,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ) * BohrR,
                                                        );
                                                    }
                                                } else if CGlobals::coordinates_unit
                                                    == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13544: {
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ),
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ),
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ),
                                                        );
                                                    }
                                                } else if CGlobals::coordinates_unit
                                                    == 2 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13547: {
                                                        tmpxyz[1 as ::core::ffi::c_int as usize] =
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) - CGlobals::Grid_Origin
                                                                [1 as ::core::ffi::c_int as usize];
                                                        tmpxyz[2 as ::core::ffi::c_int as usize] =
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ) - CGlobals::Grid_Origin
                                                                [2 as ::core::ffi::c_int as usize];
                                                        tmpxyz[3 as ::core::ffi::c_int as usize] =
                                                            *(*(*neb_atom_coordinates.offset(
                                                                (CGlobals::NEB_Num_Images
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ) - CGlobals::Grid_Origin
                                                                [3 as ::core::ffi::c_int as usize];
                                                        c1 = Dot_Product(
                                                            &raw mut tmpxyz
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut *(&raw mut CGlobals::rtv
                                                                as *mut [::core::ffi::c_double; 4])
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                as *mut ::core::ffi::c_double,
                                                        ) * 0.5f64
                                                            / PI;
                                                        c2 = Dot_Product(
                                                            &raw mut tmpxyz
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut *(&raw mut CGlobals::rtv
                                                                as *mut [::core::ffi::c_double; 4])
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                as *mut ::core::ffi::c_double,
                                                        ) * 0.5f64
                                                            / PI;
                                                        c3 = Dot_Product(
                                                            &raw mut tmpxyz
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut *(&raw mut CGlobals::rtv
                                                                as *mut [::core::ffi::c_double; 4])
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                as *mut ::core::ffi::c_double,
                                                        ) * 0.5f64
                                                            / PI;
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            c1,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            c2,
                                                        );
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"  %18.14f\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            c3,
                                                        );
                                                    }
                                                }
                                                while !tp.is_null() {
                                                    'port_c_scope_13503: {
                                                        tp = strtok(
                                                            ::core::ptr::null_mut::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            b" \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        if !tp.is_null() {
                                                            fprintf(
                                                                fp1,
                                                                b"     %s\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                tp,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            } else if strncmp(
                                &raw mut st1 as *mut ::core::ffi::c_char,
                                b"scf.restart\0" as *const u8 as *const ::core::ffi::c_char,
                                11 as size_t,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_13348: {
                                    fprintf(
                                        fp1,
                                        b"scf.restart    on\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    restart_flag = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_13349: {
                                    po = 0 as ::core::ffi::c_int;
                                    'port_c_scope_13351: {
                                        p = 1 as ::core::ffi::c_int;
                                        while p <= CGlobals::NEB_Num_Images {
                                            'port_c_scope_13372: {
                                                k = log10(p as ::core::ffi::c_double)
                                                    as ::core::ffi::c_int
                                                    + 1 as ::core::ffi::c_int;
                                                sprintf(
                                                    &raw mut keyword as *mut ::core::ffi::c_char,
                                                    b"<neb%i.atoms.speciesandcoordinates\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    p,
                                                );
                                                if strncmp(
                                                    &raw mut st1 as *mut ::core::ffi::c_char,
                                                    &raw mut keyword as *mut ::core::ffi::c_char,
                                                    (32 as ::core::ffi::c_int + k) as size_t,
                                                ) == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13377: {
                                                        po = 1 as ::core::ffi::c_int;
                                                        'port_c_scope_13379: {
                                                            i = 1 as ::core::ffi::c_int;
                                                            while i <= CGlobals::atomnum {
                                                                fgets(
                                                                    &raw mut st
                                                                        as *mut ::core::ffi::c_char,
                                                                    800 as ::core::ffi::c_int,
                                                                    fp2,
                                                                );
                                                                i += 1;
                                                            }
                                                        }
                                                        fgets(
                                                            &raw mut st as *mut ::core::ffi::c_char,
                                                            800 as ::core::ffi::c_int,
                                                            fp2,
                                                        );
                                                    }
                                                }
                                            }
                                            p += 1;
                                        }
                                    }
                                    if po == 0 as ::core::ffi::c_int {
                                        fprintf(
                                            fp1,
                                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut st as *mut ::core::ffi::c_char,
                                        );
                                    }
                                }
                            }
                        }
                    }
                    fclose(fp2);
                }
            }
            if restart_flag == 0 as ::core::ffi::c_int {
                'port_c_scope_13314: {
                    fprintf(
                        fp1,
                        b"\n\nscf.restart    on\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            'port_c_scope_12613: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_12625: {
                        fp2 = fopen(
                            fname_original as *const ::core::ffi::c_char,
                            b"r\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if !fp2.is_null() {
                            'port_c_scope_12629: {
                                while !fgets(
                                    &raw mut st as *mut ::core::ffi::c_char,
                                    800 as ::core::ffi::c_int,
                                    fp2,
                                )
                                .is_null()
                                {
                                    'port_c_scope_12639: {
                                        string_tolower(
                                            &raw mut st as *mut ::core::ffi::c_char,
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                        );
                                        if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"<atoms.speciesandcoordinates\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            28 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12643: {
                                                fprintf(
                                                    fp1,
                                                    b"\n<NEB%d.Atoms.SpeciesAndCoordinates\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    p,
                                                );
                                                'port_c_scope_12676: {
                                                    k = 1 as ::core::ffi::c_int;
                                                    while k <= CGlobals::atomnum {
                                                        'port_c_scope_12680: {
                                                            fgets(
                                                                &raw mut st
                                                                    as *mut ::core::ffi::c_char,
                                                                800 as ::core::ffi::c_int,
                                                                fp2,
                                                            );
                                                            string_tolower(
                                                                &raw mut st
                                                                    as *mut ::core::ffi::c_char,
                                                                &raw mut st1
                                                                    as *mut ::core::ffi::c_char,
                                                            );
                                                            tp = strtok(
                                                                &raw mut st
                                                                    as *mut ::core::ffi::c_char,
                                                                b" \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                            if !tp.is_null() {
                                                                fprintf(
                                                                    fp1,
                                                                    b"%4s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    tp,
                                                                );
                                                            }
                                                            tp = strtok(
                                                                ::core::ptr::null_mut::<
                                                                    ::core::ffi::c_char,
                                                                >(
                                                                ),
                                                                b" \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                            if !tp.is_null() {
                                                                fprintf(
                                                                    fp1,
                                                                    b" %4s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    tp,
                                                                );
                                                            }
                                                            if CGlobals::coordinates_unit
                                                                == 0 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_12733: {
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                                                            .offset(k as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize) * BohrR,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                                                            .offset(k as isize))
                                                                            .offset(2 as ::core::ffi::c_int as isize) * BohrR,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                                                            .offset(k as isize))
                                                                            .offset(3 as ::core::ffi::c_int as isize) * BohrR,
                                                                    );
                                                                }
                                                            } else if CGlobals::coordinates_unit
                                                                == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_12736: {
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                                                            .offset(k as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize),
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                                                            .offset(k as isize))
                                                                            .offset(2 as ::core::ffi::c_int as isize),
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                                                            .offset(k as isize))
                                                                            .offset(3 as ::core::ffi::c_int as isize),
                                                                    );
                                                                }
                                                            } else if CGlobals::coordinates_unit
                                                                == 2 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_12739: {
                                                                    tmpxyz[1 as ::core::ffi::c_int
                                                                        as usize] =
                                                                        *(*(*neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                        .offset(k as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) - CGlobals::Grid_Origin[1
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                    tmpxyz[2 as ::core::ffi::c_int
                                                                        as usize] =
                                                                        *(*(*neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                        .offset(k as isize))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) - CGlobals::Grid_Origin[2
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                    tmpxyz[3 as ::core::ffi::c_int
                                                                        as usize] =
                                                                        *(*(*neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                        .offset(k as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) - CGlobals::Grid_Origin[3
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                    c1 = Dot_Product(
                                                                        &raw mut tmpxyz as *mut ::core::ffi::c_double,
                                                                        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                                                            .offset(1 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_double,
                                                                    ) * 0.5f64 / PI;
                                                                    c2 = Dot_Product(
                                                                        &raw mut tmpxyz as *mut ::core::ffi::c_double,
                                                                        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                                                            .offset(2 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_double,
                                                                    ) * 0.5f64 / PI;
                                                                    c3 = Dot_Product(
                                                                        &raw mut tmpxyz as *mut ::core::ffi::c_double,
                                                                        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                                                            .offset(3 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_double,
                                                                    ) * 0.5f64 / PI;
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        c1,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        c2,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        c3,
                                                                    );
                                                                }
                                                            }
                                                            while !tp.is_null() {
                                                                'port_c_scope_12690: {
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    if !tp.is_null() {
                                                                        fprintf(
                                                                            fp1,
                                                                            b"     %s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            tp,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                        } else if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"atoms.speciesandcoordinates>\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            28 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12646: {
                                                fprintf(
                                                    fp1,
                                                    b"NEB%d.Atoms.SpeciesAndCoordinates>\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    p,
                                                );
                                            }
                                        }
                                    }
                                }
                                fclose(fp2);
                            }
                        }
                    }
                    p += 1;
                }
            }
            fclose(fp1);
        }
    }
}
unsafe extern "C" fn Make_XYZ_File(
    mut fname: *mut ::core::ffi::c_char,
    mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut p: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut file_neb_utot: [::core::ffi::c_char; 500] = [0; 500];
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_18530: {
            fp = fopen(
                fname as *const ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_18533: {
                    'port_c_scope_18548: {
                        p = 0 as ::core::ffi::c_int;
                        while p <= CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int {
                            'port_c_scope_18558: {
                                fprintf(
                                    fp,
                                    b"%i \n\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::atomnum,
                                );
                                fprintf(
                                    fp,
                                    b"  Image index = %3d  Energy= %8.5f (Hartree)\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    p,
                                    *(*(*neb_atom_coordinates.offset(p as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                );
                                'port_c_scope_18561: {
                                    k = 1 as ::core::ffi::c_int;
                                    while k <= CGlobals::atomnum {
                                        'port_c_scope_18565: {
                                            i = *CGlobals::WhatSpecies_NEB.offset(k as isize);
                                            j = *CGlobals::Spe_WhatAtom_NEB.offset(i as isize);
                                            fprintf(
                                                fp,
                                                b"%4s   %10.7f  %10.7f  %10.7f  %10.7f  %10.7f  %10.7f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut *(&raw mut CGlobals::Atom_Symbol
                                                    as *mut [::core::ffi::c_char; 4])
                                                    .offset(j as isize) as *mut ::core::ffi::c_char,
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) * BohrR,
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) * BohrR,
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) * BohrR,
                                                -*(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(4 as ::core::ffi::c_int as isize),
                                                -*(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(5 as ::core::ffi::c_int as isize),
                                                -*(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(6 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            p += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_18534: {
                    printf(
                        b"failure of saving the xyz file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp);
                }
            }
        }
    }
}
unsafe extern "C" fn Make_MD_File(
    mut fname: *mut ::core::ffi::c_char,
    mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut p: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_18155: {
            fp = fopen(
                fname as *const ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_18158: {
                    'port_c_scope_18174: {
                        p = 0 as ::core::ffi::c_int;
                        while p <= CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int {
                            'port_c_scope_18184: {
                                fprintf(
                                    fp,
                                    b"%i \n\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::atomnum,
                                );
                                fprintf(
                                    fp,
                                    b"  Image index = %3d  Energy= %8.5f (Hartree) \0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    p,
                                    *(*(*neb_atom_coordinates.offset(p as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                );
                                fprintf(
                                    fp,
                                    b"Cell_Vectors= \0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                'port_c_scope_18188: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= 3 as ::core::ffi::c_int {
                                        'port_c_scope_18393: {
                                            'port_c_scope_18394: {
                                                j = 1 as ::core::ffi::c_int;
                                                while j <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_18398: {
                                                        fprintf(
                                                            fp,
                                                            b"%8.5f \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            CGlobals::tv[i as usize][j as usize]
                                                                * BohrR,
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                'port_c_scope_18190: {
                                    k = 1 as ::core::ffi::c_int;
                                    while k <= CGlobals::atomnum {
                                        'port_c_scope_18194: {
                                            i = *CGlobals::WhatSpecies_NEB.offset(k as isize);
                                            j = *CGlobals::Spe_WhatAtom_NEB.offset(i as isize);
                                            fprintf(
                                                fp,
                                                b"%4s   %8.5f %8.5f %8.5f  %8.5f %8.5f %8.5f %8.5f %8.5f %8.5f  %8.5f %8.5f %8.5f %8.5f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut *(&raw mut CGlobals::Atom_Symbol
                                                    as *mut [::core::ffi::c_char; 4])
                                                    .offset(j as isize) as *mut ::core::ffi::c_char,
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) * BohrR,
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) * BohrR,
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) * BohrR,
                                                -*(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(4 as ::core::ffi::c_int as isize),
                                                -*(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(5 as ::core::ffi::c_int as isize),
                                                -*(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(6 as ::core::ffi::c_int as isize),
                                                0.0f64,
                                                0.0f64,
                                                0.0f64,
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(7 as ::core::ffi::c_int as isize),
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(8 as ::core::ffi::c_int as isize),
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(9 as ::core::ffi::c_int as isize),
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(k as isize))
                                                    .offset(10 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            p += 1;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_18159: {
                    printf(
                        b"failure of saving the md file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp);
                }
            }
        }
    }
}
unsafe extern "C" fn Update_Coordinates(
    mut iter: ::core::ffi::c_int,
    mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut p: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut norm: ::core::ffi::c_double = 0.;
    let mut dis: ::core::ffi::c_double = 0.;
    let mut dif: ::core::ffi::c_double = 0.;
    let mut Max_Force: ::core::ffi::c_double = 0.;
    let mut Max_Step: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum_E: ::core::ffi::c_double = 0.;
    let mut sum_dis: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut fileOPT: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_OPT: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fileE: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_E: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_size(CGlobals::MPI_COMM_WORLD1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    norm = 0.0f64;
    'port_c_scope_14746: {
        p = 1 as ::core::ffi::c_int;
        while p <= CGlobals::NEB_Num_Images {
            'port_c_scope_18048: {
                'port_c_scope_18049: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_18053: {
                            'port_c_scope_18054: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_18058: {
                                        norm += *(*(*neb_atom_coordinates.offset(p as isize))
                                            .offset(j as isize))
                                        .offset((k + 3 as ::core::ffi::c_int) as isize)
                                            * *(*(*neb_atom_coordinates.offset(p as isize))
                                                .offset(j as isize))
                                            .offset((k + 3 as ::core::ffi::c_int) as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            p += 1;
        }
    }
    norm = sqrt(norm);
    Max_Force = 0.0f64;
    'port_c_scope_14749: {
        p = 1 as ::core::ffi::c_int;
        while p <= CGlobals::NEB_Num_Images {
            'port_c_scope_17949: {
                'port_c_scope_17950: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_17954: {
                            sum = 0.0f64;
                            'port_c_scope_17956: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_17980: {
                                        tmp0 = *(*(*neb_atom_coordinates.offset(p as isize))
                                            .offset(j as isize))
                                        .offset((k + 3 as ::core::ffi::c_int) as isize);
                                        sum += tmp0 * tmp0;
                                    }
                                    k += 1;
                                }
                            }
                            sum = sqrt(sum);
                            if Max_Force < sum {
                                Max_Force = sum;
                            }
                        }
                        j += 1;
                    }
                }
            }
            p += 1;
        }
    }
    if Max_Force < CGlobals::MD_Opt_criterion {
        CGlobals::MD_Opt_OK = 1 as ::core::ffi::c_int;
    }
    Max_Step = DIIS_BFGS(iter, neb_atom_coordinates, norm, Max_Force);
    if myid == Host_ID {
        'port_c_scope_15038: {
            sum_E = 0.0f64;
            'port_c_scope_15040: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_15193: {
                        sum_E += *(*(*neb_atom_coordinates.offset(p as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize);
                    }
                    p += 1;
                }
            }
            sprintf(
                &raw mut fileOPT as *mut ::core::ffi::c_char,
                b"%s%s.neb.opt\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
            );
            fp_OPT = fopen(
                &raw mut fileOPT as *mut ::core::ffi::c_char,
                b"a\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_OPT.is_null() {
                'port_c_scope_15044: {
                    if iter == 1 as ::core::ffi::c_int {
                        'port_c_scope_15084: {
                            fprintf(fp_OPT, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_OPT,
                                b"#***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_OPT,
                                b"#***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_OPT,
                                b"#         History of optimization by the NEB method         \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_OPT,
                                b"#***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_OPT,
                                b"#***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(fp_OPT, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_OPT,
                                b"#     iter   SD_scaling     |Maximum force|   Maximum step        Norm        Sum of Total Energy of Images\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_OPT,
                                b"#                           (Hartree/Bohr)        (Ang)       (Hartree/Bohr)       (Hartree)  \n\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    fprintf(
                        fp_OPT,
                        b"  %3d  %15.8f  %15.8f  %15.8f  %15.8f    %15.8f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        iter,
                        CGlobals::SD_scaling,
                        Max_Force,
                        Max_Step,
                        norm,
                        sum_E,
                    );
                    fclose(fp_OPT);
                }
            } else {
                printf(
                    b"Error in saving the neb.opt file\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    if myid == Host_ID {
        'port_c_scope_14755: {
            sprintf(
                &raw mut fileE as *mut ::core::ffi::c_char,
                b"%s%s.neb.ene\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
            );
            fp_E = fopen(
                &raw mut fileE as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_E.is_null() {
                'port_c_scope_14759: {
                    fprintf(fp_E, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_E,
                        b"# 1st column: index of images, where 0 and MD.NEB.Number.Images+1 are the terminals\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_E,
                        b"# 2nd column: Total energy (Hartree) of each image\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_E,
                        b"# 3rd column: distance (Bohr) between neighbors\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_E,
                        b"# 4th column: distance (Bohr) from the image of the index 0\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_E,
                        b"# 5th column: x distance\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(fp_E, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                    sum_dis = 0.0f64;
                    'port_c_scope_14775: {
                        p = 0 as ::core::ffi::c_int;
                        while p <= CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int {
                            'port_c_scope_14786: {
                                if p != 0 as ::core::ffi::c_int {
                                    'port_c_scope_14853: {
                                        dis = 0.0f64;
                                        'port_c_scope_14860: {
                                            j = 1 as ::core::ffi::c_int;
                                            while j <= CGlobals::atomnum {
                                                'port_c_scope_14864: {
                                                    'port_c_scope_14865: {
                                                        k = 1 as ::core::ffi::c_int;
                                                        while k <= 3 as ::core::ffi::c_int {
                                                            'port_c_scope_14869: {
                                                                dif = *(*(*neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize)
                                                                    - *(*(*neb_atom_coordinates
                                                                        .offset(
                                                                        (p - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize);
                                                                dis += dif * dif;
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_14854: {
                                        dis = 0.0f64;
                                    }
                                }
                                sum_dis += dis;
                                fprintf(
                                    fp_E,
                                    b"  %3d  %15.8f  %15.8f  %15.8f  %15.8f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    p,
                                    *(*(*neb_atom_coordinates.offset(p as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                    dis,
                                    sum_dis,
                                    *(*(*neb_atom_coordinates.offset(p as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        * BohrR
                                        - *(*(*neb_atom_coordinates.offset(p as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                            * BohrR,
                                );
                            }
                            p += 1;
                        }
                    }
                    fclose(fp_E);
                }
            } else {
                printf(
                    b"Error in saving the neb.ene file\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
}
unsafe extern "C" fn DIIS_BFGS(
    mut iter: ::core::ffi::c_int,
    mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
    mut norm: ::core::ffi::c_double,
    mut Max_Force: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut p: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut dim: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut c0: ::core::ffi::c_double = 0.;
    let mut c1: ::core::ffi::c_double = 0.;
    let mut Max_Step: ::core::ffi::c_double = 0.;
    let mut scaleF: ::core::ffi::c_double = 0.;
    let mut SD_min: ::core::ffi::c_double = 0.;
    let mut SD_max: ::core::ffi::c_double = 0.;
    let mut SD_init: ::core::ffi::c_double = 0.;
    let mut dt: ::core::ffi::c_double = 0.;
    let mut dif_g: ::core::ffi::c_double = 0.;
    let mut dif_x: ::core::ffi::c_double = 0.;
    let mut dif_x1: ::core::ffi::c_double = 0.;
    let mut dif_x2: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut JOBB: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut max_A: ::core::ffi::c_double = 0.;
    let mut RR: ::core::ffi::c_double = 0.;
    let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut LDA: INTEGER = 0;
    let mut LWORK: INTEGER = 0;
    let mut info: INTEGER = 0;
    let mut N: INTEGER = 0;
    if iter < CGlobals::OptStartDIIS {
        'port_c_scope_15263: {
            'port_c_scope_17505: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_17832: {
                        'port_c_scope_17833: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_17837: {
                                    'port_c_scope_17838: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 6 as ::core::ffi::c_int {
                                            'port_c_scope_17842: {
                                                *(*(*(*CGlobals::His_neb_atom_coordinates
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(p as isize))
                                                .offset(j as isize))
                                                .offset(k as isize) =
                                                    *(*(*(*CGlobals::His_neb_atom_coordinates
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                    .offset(p as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize);
                                                *(*(*(*CGlobals::His_neb_atom_coordinates
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(p as isize))
                                                .offset(j as isize))
                                                .offset(k as isize) = *(*(*neb_atom_coordinates
                                                    .offset(p as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    p += 1;
                }
            }
            dt = 41.3411f64 * 4.0f64;
            SD_init = dt * dt / 1836.1526f64;
            SD_max = SD_init * 10.0f64;
            SD_min = SD_init * 0.005f64;
            if iter == 1 as ::core::ffi::c_int {
                'port_c_scope_17610: {
                    CGlobals::SD_scaling_user = Max_Force / BohrR / 5.0f64;
                    CGlobals::SD_scaling = CGlobals::SD_scaling_user / (Max_Force + 1.0e-10f64);
                    if SD_max < CGlobals::SD_scaling {
                        CGlobals::SD_scaling = SD_max;
                    }
                    if CGlobals::SD_scaling < SD_min {
                        CGlobals::SD_scaling = SD_min;
                    }
                    CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize] = norm;
                }
            } else {
                'port_c_scope_17611: {
                    if CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize] < norm
                        && iter % 4 as ::core::ffi::c_int == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_17690: {
                            CGlobals::SD_scaling = CGlobals::SD_scaling / 4.0f64;
                        }
                    } else if CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize]
                        < CGlobals::Past_Norm[2 as ::core::ffi::c_int as usize]
                        && norm < CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize]
                        && iter % 4 as ::core::ffi::c_int == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_17693: {
                            CGlobals::SD_scaling = CGlobals::SD_scaling * 1.2f64;
                        }
                    }
                    if SD_max < CGlobals::SD_scaling {
                        CGlobals::SD_scaling = SD_max;
                    }
                    if CGlobals::SD_scaling < SD_min {
                        CGlobals::SD_scaling = SD_min;
                    }
                    CGlobals::Past_Norm[5 as ::core::ffi::c_int as usize] =
                        CGlobals::Past_Norm[4 as ::core::ffi::c_int as usize];
                    CGlobals::Past_Norm[4 as ::core::ffi::c_int as usize] =
                        CGlobals::Past_Norm[3 as ::core::ffi::c_int as usize];
                    CGlobals::Past_Norm[3 as ::core::ffi::c_int as usize] =
                        CGlobals::Past_Norm[2 as ::core::ffi::c_int as usize];
                    CGlobals::Past_Norm[2 as ::core::ffi::c_int as usize] =
                        CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize];
                    CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize] = norm;
                }
            }
            Max_Step = 0.0f64;
            'port_c_scope_17512: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_17516: {
                        'port_c_scope_17517: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_17521: {
                                    'port_c_scope_17522: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_17526: {
                                                tmp = CGlobals::SD_scaling
                                                    * *(*(*neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(j as isize))
                                                    .offset((k + 3 as ::core::ffi::c_int) as isize);
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize) -= tmp;
                                                if Max_Step < fabs(tmp) {
                                                    Max_Step = fabs(tmp);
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
                    p += 1;
                }
            }
        }
    } else {
        'port_c_scope_15264: {
            'port_c_scope_15265: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_17384: {
                        'port_c_scope_17385: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_17389: {
                                    'port_c_scope_17390: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 6 as ::core::ffi::c_int {
                                            'port_c_scope_17394: {
                                                'port_c_scope_17395: {
                                                    m = CGlobals::M_GDIIS_HISTORY
                                                        - 1 as ::core::ffi::c_int;
                                                    while (0 as ::core::ffi::c_int) < m {
                                                        'port_c_scope_17431: {
                                                            *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                .offset(m as isize))
                                                            .offset(p as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize) =
                                                                *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                    .offset(
                                                                        (m - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                .offset(p as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize);
                                                        }
                                                        m -= 1;
                                                    }
                                                }
                                                *(*(*(*CGlobals::His_neb_atom_coordinates
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(p as isize))
                                                .offset(j as isize))
                                                .offset(k as isize) = *(*(*neb_atom_coordinates
                                                    .offset(p as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    p += 1;
                }
            }
            dim = iter - CGlobals::OptStartDIIS + 1 as ::core::ffi::c_int;
            if CGlobals::M_GDIIS_HISTORY < dim {
                dim = CGlobals::M_GDIIS_HISTORY;
            }
            A = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((dim + 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((dim + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            B = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((dim + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_15270: {
                m = 0 as ::core::ffi::c_int;
                while m < dim {
                    'port_c_scope_17205: {
                        'port_c_scope_17206: {
                            n = 0 as ::core::ffi::c_int;
                            while n < dim {
                                'port_c_scope_17210: {
                                    sum = 0.0f64;
                                    'port_c_scope_17212: {
                                        p = 1 as ::core::ffi::c_int;
                                        while p <= CGlobals::NEB_Num_Images {
                                            'port_c_scope_17234: {
                                                'port_c_scope_17235: {
                                                    j = 1 as ::core::ffi::c_int;
                                                    while j <= CGlobals::atomnum {
                                                        'port_c_scope_17239: {
                                                            'port_c_scope_17240: {
                                                                k = 4 as ::core::ffi::c_int;
                                                                while k <= 6 as ::core::ffi::c_int {
                                                                    'port_c_scope_17244: {
                                                                        sum
                                                                            += *(*(*(*CGlobals::His_neb_atom_coordinates.offset(m as isize))
                                                                                .offset(p as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize)
                                                                                * *(*(*(*CGlobals::His_neb_atom_coordinates.offset(n as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            p += 1;
                                        }
                                    }
                                    *A.offset((m * (dim + 1 as ::core::ffi::c_int) + n) as isize) =
                                        sum;
                                }
                                n += 1;
                            }
                        }
                    }
                    m += 1;
                }
            }
            max_A = 0.0f64;
            'port_c_scope_15272: {
                m = 0 as ::core::ffi::c_int;
                while m < dim {
                    'port_c_scope_17144: {
                        'port_c_scope_17145: {
                            n = 0 as ::core::ffi::c_int;
                            while n < dim {
                                'port_c_scope_17149: {
                                    RR = fabs(*A.offset(
                                        (m * (dim + 1 as ::core::ffi::c_int) + n) as isize,
                                    ));
                                    if max_A < RR {
                                        max_A = RR;
                                    }
                                }
                                n += 1;
                            }
                        }
                    }
                    m += 1;
                }
            }
            max_A = 1.0f64 / max_A;
            'port_c_scope_15274: {
                m = 0 as ::core::ffi::c_int;
                while m < dim {
                    'port_c_scope_17093: {
                        'port_c_scope_17094: {
                            n = 0 as ::core::ffi::c_int;
                            while n < dim {
                                'port_c_scope_17098: {
                                    *A.offset(
                                        (m * (dim + 1 as ::core::ffi::c_int) + n) as isize,
                                    ) *= max_A;
                                }
                                n += 1;
                            }
                        }
                    }
                    m += 1;
                }
            }
            'port_c_scope_15275: {
                m = 0 as ::core::ffi::c_int;
                while m < dim {
                    'port_c_scope_17047: {
                        *A.offset((m * (dim + 1 as ::core::ffi::c_int) + dim) as isize) = 1.0f64;
                        *A.offset((dim * (dim + 1 as ::core::ffi::c_int) + m) as isize) = 1.0f64;
                    }
                    m += 1;
                }
            }
            *A.offset((dim * (dim + 1 as ::core::ffi::c_int) + dim) as isize) = 0.0f64;
            'port_c_scope_15277: {
                m = 0 as ::core::ffi::c_int;
                while m < dim {
                    *B.offset(m as isize) = 0.0f64;
                    m += 1;
                }
            }
            *B.offset(dim as isize) = 1.0f64;
            N = (dim + 1 as ::core::ffi::c_int) as INTEGER;
            LDA = (dim + 1 as ::core::ffi::c_int) as INTEGER;
            LWORK = (dim + 1 as ::core::ffi::c_int) as INTEGER;
            work = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(LWORK as size_t),
            ) as *mut ::core::ffi::c_double;
            ipiv = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((dim + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            i = 1 as ::core::ffi::c_int;
            dsysv_(
                JOBB,
                &raw mut N,
                &raw mut i,
                A,
                &raw mut LDA,
                ipiv as *mut INTEGER,
                B,
                &raw mut LDA,
                work,
                &raw mut LWORK,
                &raw mut info,
            );
            if info != 0 as ::core::ffi::c_int {
                printf(
                    b" ERROR in dsysv_, info=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    info,
                );
                CGlobals::MD_Opt_OK = 1 as ::core::ffi::c_int;
            } else {
                'port_c_scope_15287: {
                    p = 1 as ::core::ffi::c_int;
                    while p <= CGlobals::NEB_Num_Images {
                        'port_c_scope_16732: {
                            'port_c_scope_16733: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= CGlobals::atomnum {
                                    'port_c_scope_16737: {
                                        'port_c_scope_16738: {
                                            k = 1 as ::core::ffi::c_int;
                                            while k <= 3 as ::core::ffi::c_int {
                                                'port_c_scope_16742: {
                                                    sum0 = 0.0f64;
                                                    sum1 = 0.0f64;
                                                    'port_c_scope_16745: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < dim {
                                                            'port_c_scope_16786: {
                                                                sum0
                                                                    += *B.offset(m as isize)
                                                                        * *(*(*(*CGlobals::His_neb_atom_coordinates.offset(m as isize))
                                                                            .offset(p as isize))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize);
                                                                sum1
                                                                    += *B.offset(m as isize)
                                                                        * *(*(*(*CGlobals::His_neb_atom_coordinates.offset(m as isize))
                                                                            .offset(p as isize))
                                                                            .offset(j as isize))
                                                                            .offset((k + 3 as ::core::ffi::c_int) as isize);
                                                            }
                                                            m += 1;
                                                        }
                                                    }
                                                    *(*(*neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize) = sum0;
                                                    *(*(*neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(j as isize))
                                                    .offset(
                                                        (k + 3 as ::core::ffi::c_int) as isize,
                                                    ) = sum1;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                        }
                        p += 1;
                    }
                }
            }
            free(work as *mut ::core::ffi::c_void);
            free(ipiv as *mut ::core::ffi::c_void);
            free(A as *mut ::core::ffi::c_void);
            free(B as *mut ::core::ffi::c_void);
            if iter == CGlobals::OptStartDIIS {
                'port_c_scope_15758: {
                    'port_c_scope_16564: {
                        p1 = 1 as ::core::ffi::c_int;
                        while p1 <= CGlobals::NEB_Num_Images {
                            'port_c_scope_16568: {
                                'port_c_scope_16569: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= CGlobals::atomnum {
                                        'port_c_scope_16573: {
                                            'port_c_scope_16574: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_16578: {
                                                        'port_c_scope_16579: {
                                                            p2 = 1 as ::core::ffi::c_int;
                                                            while p2 <= CGlobals::NEB_Num_Images {
                                                                'port_c_scope_16611: {
                                                                    'port_c_scope_16612: {
                                                                        i2 =
                                                                            1 as ::core::ffi::c_int;
                                                                        while i2
                                                                            <= CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_16616: {
                                                                                'port_c_scope_16617: {
                                                                                    j2 = 1 as ::core::ffi::c_int;
                                                                                    while j2 <= 3 as ::core::ffi::c_int {
                                                                                        'port_c_scope_16621: {
                                                                                            *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize)).offset(i1 as isize))
                                                                                                .offset(j1 as isize))
                                                                                                .offset(p2 as isize))
                                                                                                .offset(i2 as isize))
                                                                                                .offset(j2 as isize) = 0.0f64;
                                                                                        }
                                                                                        j2 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            i2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                p2 += 1;
                                                            }
                                                        }
                                                        *(*(*(*(*(*CGlobals::InvHess
                                                            .offset(p1 as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize))
                                                        .offset(p1 as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize) = 1.0f64;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            p1 += 1;
                        }
                    }
                }
            } else {
                'port_c_scope_15759: {
                    'port_c_scope_15760: {
                        p1 = 1 as ::core::ffi::c_int;
                        while p1 <= CGlobals::NEB_Num_Images {
                            'port_c_scope_16396: {
                                'port_c_scope_16397: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= CGlobals::atomnum {
                                        'port_c_scope_16401: {
                                            'port_c_scope_16402: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_16406: {
                                                        sum = 0.0f64;
                                                        'port_c_scope_16408: {
                                                            p2 = 1 as ::core::ffi::c_int;
                                                            while p2 <= CGlobals::NEB_Num_Images {
                                                                'port_c_scope_16430: {
                                                                    'port_c_scope_16431: {
                                                                        i2 =
                                                                            1 as ::core::ffi::c_int;
                                                                        while i2
                                                                            <= CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_16435: {
                                                                                'port_c_scope_16436: {
                                                                                    j2 = 1 as ::core::ffi::c_int;
                                                                                    while j2 <= 3 as ::core::ffi::c_int {
                                                                                        'port_c_scope_16440: {
                                                                                            dif_g = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(p2 as isize))
                                                                                                .offset(i2 as isize))
                                                                                                .offset((j2 + 3 as ::core::ffi::c_int) as isize)
                                                                                                - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(p2 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset((j2 + 3 as ::core::ffi::c_int) as isize);
                                                                                            sum
                                                                                                += *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize))
                                                                                                    .offset(i1 as isize))
                                                                                                    .offset(j1 as isize))
                                                                                                    .offset(p2 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j2 as isize) * dif_g;
                                                                                        }
                                                                                        j2 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            i2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                p2 += 1;
                                                            }
                                                        }
                                                        *(*(*CGlobals::Vec0.offset(p1 as isize))
                                                            .offset(i1 as isize))
                                                        .offset(j1 as isize) = sum;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            p1 += 1;
                        }
                    }
                    tmp1 = 0.0f64;
                    'port_c_scope_15762: {
                        p2 = 1 as ::core::ffi::c_int;
                        while p2 <= CGlobals::NEB_Num_Images {
                            'port_c_scope_16268: {
                                'port_c_scope_16269: {
                                    i2 = 1 as ::core::ffi::c_int;
                                    while i2 <= CGlobals::atomnum {
                                        'port_c_scope_16273: {
                                            'port_c_scope_16274: {
                                                j2 = 1 as ::core::ffi::c_int;
                                                while j2 <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_16278: {
                                                        dif_x = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(p2 as isize))
                                                        .offset(i2 as isize))
                                                        .offset(j2 as isize)
                                                            - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(p2 as isize))
                                                            .offset(i2 as isize))
                                                            .offset(j2 as isize);
                                                        dif_g = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(p2 as isize))
                                                        .offset(i2 as isize))
                                                        .offset(
                                                            (j2 + 3 as ::core::ffi::c_int) as isize,
                                                        )
                                                            - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(p2 as isize))
                                                            .offset(i2 as isize))
                                                            .offset(
                                                                (j2 + 3 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                        tmp1 += dif_x * dif_g;
                                                    }
                                                    j2 += 1;
                                                }
                                            }
                                        }
                                        i2 += 1;
                                    }
                                }
                            }
                            p2 += 1;
                        }
                    }
                    tmp2 = 0.0f64;
                    'port_c_scope_15764: {
                        p2 = 1 as ::core::ffi::c_int;
                        while p2 <= CGlobals::NEB_Num_Images {
                            'port_c_scope_16165: {
                                'port_c_scope_16166: {
                                    i2 = 1 as ::core::ffi::c_int;
                                    while i2 <= CGlobals::atomnum {
                                        'port_c_scope_16170: {
                                            'port_c_scope_16171: {
                                                j2 = 1 as ::core::ffi::c_int;
                                                while j2 <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_16175: {
                                                        dif_g = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(p2 as isize))
                                                        .offset(i2 as isize))
                                                        .offset(
                                                            (j2 + 3 as ::core::ffi::c_int) as isize,
                                                        )
                                                            - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(p2 as isize))
                                                            .offset(i2 as isize))
                                                            .offset(
                                                                (j2 + 3 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                        tmp2 += dif_g
                                                            * *(*(*CGlobals::Vec0
                                                                .offset(p2 as isize))
                                                            .offset(i2 as isize))
                                                            .offset(j2 as isize);
                                                    }
                                                    j2 += 1;
                                                }
                                            }
                                        }
                                        i2 += 1;
                                    }
                                }
                            }
                            p2 += 1;
                        }
                    }
                    c0 = (tmp1 + tmp2) / (tmp1 * tmp1);
                    c1 = -1.0f64 / tmp1;
                    'port_c_scope_15767: {
                        p1 = 1 as ::core::ffi::c_int;
                        while p1 <= CGlobals::NEB_Num_Images {
                            'port_c_scope_15771: {
                                'port_c_scope_15772: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= CGlobals::atomnum {
                                        'port_c_scope_15776: {
                                            'port_c_scope_15777: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_15781: {
                                                        'port_c_scope_15782: {
                                                            p2 = 1 as ::core::ffi::c_int;
                                                            while p2 <= CGlobals::NEB_Num_Images {
                                                                'port_c_scope_15786: {
                                                                    'port_c_scope_15787: {
                                                                        i2 =
                                                                            1 as ::core::ffi::c_int;
                                                                        while i2
                                                                            <= CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_15791: {
                                                                                'port_c_scope_15792: {
                                                                                    j2 = 1 as ::core::ffi::c_int;
                                                                                    while j2 <= 3 as ::core::ffi::c_int {
                                                                                        'port_c_scope_15796: {
                                                                                            dif_x1 = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(p1 as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(j1 as isize)
                                                                                                - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(p1 as isize))
                                                                                                    .offset(i1 as isize))
                                                                                                    .offset(j1 as isize);
                                                                                            dif_x2 = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(p2 as isize))
                                                                                                .offset(i2 as isize))
                                                                                                .offset(j2 as isize)
                                                                                                - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(p2 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j2 as isize);
                                                                                            *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize)).offset(i1 as isize))
                                                                                                .offset(j1 as isize))
                                                                                                .offset(p2 as isize))
                                                                                                .offset(i2 as isize))
                                                                                                .offset(j2 as isize) += c0 * dif_x1 * dif_x2;
                                                                                            dif_x1 = *(*(*CGlobals::Vec0.offset(p1 as isize)).offset(i1 as isize))
                                                                                                .offset(j1 as isize);
                                                                                            dif_x2 = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(p2 as isize))
                                                                                                .offset(i2 as isize))
                                                                                                .offset(j2 as isize)
                                                                                                - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(p2 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j2 as isize);
                                                                                            *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize)).offset(i1 as isize))
                                                                                                .offset(j1 as isize))
                                                                                                .offset(p2 as isize))
                                                                                                .offset(i2 as isize))
                                                                                                .offset(j2 as isize) += c1 * dif_x1 * dif_x2;
                                                                                            dif_x1 = *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(p1 as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(j1 as isize)
                                                                                                - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(p1 as isize))
                                                                                                    .offset(i1 as isize))
                                                                                                    .offset(j1 as isize);
                                                                                            dif_x2 = *(*(*CGlobals::Vec0.offset(p2 as isize)).offset(i2 as isize))
                                                                                                .offset(j2 as isize);
                                                                                            *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize)).offset(i1 as isize))
                                                                                                .offset(j1 as isize))
                                                                                                .offset(p2 as isize))
                                                                                                .offset(i2 as isize))
                                                                                                .offset(j2 as isize) += c1 * dif_x1 * dif_x2;
                                                                                        }
                                                                                        j2 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            i2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                p2 += 1;
                                                            }
                                                        }
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            p1 += 1;
                        }
                    }
                }
            }
            if 0.7f64 < Max_Force {
                scaleF = 0.1f64;
            } else if 0.30f64 < Max_Force {
                scaleF = 0.2f64;
            } else if 0.10f64 < Max_Force {
                scaleF = 0.3f64;
            } else if 0.05f64 < Max_Force {
                scaleF = 0.4f64;
            } else if 0.020f64 < Max_Force {
                scaleF = 0.5f64;
            } else if 0.010f64 < Max_Force {
                scaleF = 0.6f64;
            } else if 0.0050f64 < Max_Force {
                scaleF = 0.7f64;
            } else if 0.0020f64 < Max_Force {
                scaleF = 0.8f64;
            } else if 0.0010f64 < Max_Force {
                scaleF = 0.9f64;
            } else {
                scaleF = 1.0f64;
            }
            'port_c_scope_15294: {
                p1 = 1 as ::core::ffi::c_int;
                while p1 <= CGlobals::NEB_Num_Images {
                    'port_c_scope_15517: {
                        'port_c_scope_15518: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= CGlobals::atomnum {
                                'port_c_scope_15522: {
                                    'port_c_scope_15523: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_15527: {
                                                sum1 = 0.0f64;
                                                'port_c_scope_15529: {
                                                    p2 = 1 as ::core::ffi::c_int;
                                                    while p2 <= CGlobals::NEB_Num_Images {
                                                        'port_c_scope_15558: {
                                                            'port_c_scope_15559: {
                                                                i2 = 1 as ::core::ffi::c_int;
                                                                while i2 <= CGlobals::atomnum {
                                                                    'port_c_scope_15563: {
                                                                        'port_c_scope_15564: {
                                                                            j2 = 1 as ::core::ffi::c_int;
                                                                            while j2 <= 3 as ::core::ffi::c_int {
                                                                                'port_c_scope_15568: {
                                                                                    tmp = *(*(*neb_atom_coordinates.offset(p2 as isize))
                                                                                        .offset(i2 as isize))
                                                                                        .offset((j2 + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum1
                                                                                        += *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize))
                                                                                            .offset(i1 as isize))
                                                                                            .offset(j1 as isize))
                                                                                            .offset(p2 as isize))
                                                                                            .offset(i2 as isize))
                                                                                            .offset(j2 as isize) * tmp;
                                                                                }
                                                                                j2 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    i2 += 1;
                                                                }
                                                            }
                                                        }
                                                        p2 += 1;
                                                    }
                                                }
                                                *(*(*neb_atom_coordinates.offset(p1 as isize))
                                                    .offset(i1 as isize))
                                                .offset(j1 as isize) -= scaleF * sum1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                    p1 += 1;
                }
            }
            Max_Step = 0.0f64;
            'port_c_scope_15296: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_15428: {
                        'port_c_scope_15429: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_15433: {
                                    'port_c_scope_15434: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_15438: {
                                                dif_x = fabs(
                                                    *(*(*neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize)
                                                        - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(p as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize),
                                                );
                                                if Max_Step < dif_x {
                                                    Max_Step = dif_x;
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
                    p += 1;
                }
            }
            if Criterion_Max_Step < Max_Step {
                'port_c_scope_15299: {
                    'port_c_scope_15300: {
                        p = 1 as ::core::ffi::c_int;
                        while p <= CGlobals::NEB_Num_Images {
                            'port_c_scope_15309: {
                                'port_c_scope_15310: {
                                    j = 1 as ::core::ffi::c_int;
                                    while j <= CGlobals::atomnum {
                                        'port_c_scope_15314: {
                                            'port_c_scope_15315: {
                                                k = 1 as ::core::ffi::c_int;
                                                while k <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_15319: {
                                                        dif_x = *(*(*neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize)
                                                            - *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(p as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize);
                                                        *(*(*neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize) =
                                                            *(*(*(*CGlobals::His_neb_atom_coordinates
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(p as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize)
                                                                + dif_x / Max_Step
                                                                    * Criterion_Max_Step;
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            p += 1;
                        }
                    }
                    Max_Step = Criterion_Max_Step;
                }
            }
        }
    }
    return Max_Step;
}
unsafe extern "C" fn Steepest_Decent(
    mut iter: ::core::ffi::c_int,
    mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
    mut norm: ::core::ffi::c_double,
    mut Max_Force: ::core::ffi::c_double,
) {
    let mut p: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut SD_min: ::core::ffi::c_double = 0.;
    let mut SD_max: ::core::ffi::c_double = 0.;
    let mut SD_init: ::core::ffi::c_double = 0.;
    SD_init = 0.1f64 / (Max_Force + 1.0e-10f64);
    SD_max = SD_init * 20.0f64;
    SD_min = SD_init * 0.05f64;
    if iter == 1 as ::core::ffi::c_int {
        'port_c_scope_34707: {
            CGlobals::SD_scaling = 0.1f64 / (Max_Force + 1.0e-10f64);
        }
    } else {
        'port_c_scope_34708: {
            if CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize] < norm
                && iter % 4 as ::core::ffi::c_int == 1 as ::core::ffi::c_int
            {
                'port_c_scope_34763: {
                    CGlobals::SD_scaling = CGlobals::SD_scaling / 4.0f64;
                }
            } else if CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize]
                < CGlobals::Past_Norm[2 as ::core::ffi::c_int as usize]
                && norm < CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize]
                && iter % 4 as ::core::ffi::c_int == 1 as ::core::ffi::c_int
            {
                'port_c_scope_34766: {
                    CGlobals::SD_scaling = CGlobals::SD_scaling * 1.2f64;
                }
            }
            CGlobals::Past_Norm[5 as ::core::ffi::c_int as usize] =
                CGlobals::Past_Norm[4 as ::core::ffi::c_int as usize];
            CGlobals::Past_Norm[4 as ::core::ffi::c_int as usize] =
                CGlobals::Past_Norm[3 as ::core::ffi::c_int as usize];
            CGlobals::Past_Norm[3 as ::core::ffi::c_int as usize] =
                CGlobals::Past_Norm[2 as ::core::ffi::c_int as usize];
            CGlobals::Past_Norm[2 as ::core::ffi::c_int as usize] =
                CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize];
            CGlobals::Past_Norm[1 as ::core::ffi::c_int as usize] = norm;
        }
    }
    if SD_max < CGlobals::SD_scaling {
        CGlobals::SD_scaling = SD_max;
    }
    if CGlobals::SD_scaling < SD_min {
        CGlobals::SD_scaling = SD_min;
    }
    'port_c_scope_34609: {
        p = 1 as ::core::ffi::c_int;
        while p <= CGlobals::NEB_Num_Images {
            'port_c_scope_34613: {
                'port_c_scope_34614: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_34618: {
                            'port_c_scope_34619: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_34623: {
                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                            .offset(j as isize))
                                        .offset(k as isize) -= CGlobals::SD_scaling
                                            * *(*(*neb_atom_coordinates.offset(p as isize))
                                                .offset(j as isize))
                                            .offset((k + 3 as ::core::ffi::c_int) as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            p += 1;
        }
    };
}
unsafe extern "C" fn Calc_NEB_Gradients(
    mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut pmax: ::core::ffi::c_int = 0;
    let mut tangents: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut dtmp1: ::core::ffi::c_double = 0.;
    let mut dtmp2: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut prod1: ::core::ffi::c_double = 0.;
    let mut sconst: ::core::ffi::c_double = 0.;
    let mut vmax: ::core::ffi::c_double = 0.;
    let mut Dvmax: ::core::ffi::c_double = 0.;
    let mut Dvmin: ::core::ffi::c_double = 0.;
    let mut vm: ::core::ffi::c_double = 0.;
    let mut vi: ::core::ffi::c_double = 0.;
    let mut vp: ::core::ffi::c_double = 0.;
    let mut dis1: ::core::ffi::c_double = 0.;
    let mut dis2: ::core::ffi::c_double = 0.;
    let mut dif: ::core::ffi::c_double = 0.;
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    tangents = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_18786: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_20026: {
                let fresh10 = &raw mut *tangents.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_20028: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_20032: {
                            let fresh11 =
                                &raw mut *(*tangents.offset(i as isize)).offset(j as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(4 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_20034: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 4 as ::core::ffi::c_int {
                                    *(*(*tangents.offset(i as isize)).offset(j as isize))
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
    'port_c_scope_18787: {
        p = 1 as ::core::ffi::c_int;
        while p <= CGlobals::NEB_Num_Images {
            'port_c_scope_19324: {
                vm = *(*(*neb_atom_coordinates.offset((p - 1 as ::core::ffi::c_int) as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
                vi = *(*(*neb_atom_coordinates.offset((p + 0 as ::core::ffi::c_int) as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
                vp = *(*(*neb_atom_coordinates.offset((p + 1 as ::core::ffi::c_int) as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
                if vm < vi && vi < vp {
                    'port_c_scope_19444: {
                        'port_c_scope_19886: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_19890: {
                                    'port_c_scope_19891: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_19895: {
                                                *(*(*tangents.offset(p as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize) = *(*(*neb_atom_coordinates
                                                    .offset(
                                                        (p + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                .offset(j as isize))
                                                .offset(k as isize)
                                                    - *(*(*neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                } else if vp < vi && vi < vm {
                    'port_c_scope_19447: {
                        'port_c_scope_19805: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_19809: {
                                    'port_c_scope_19810: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_19814: {
                                                *(*(*tangents.offset(p as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize) = *(*(*neb_atom_coordinates
                                                    .offset(p as isize))
                                                .offset(j as isize))
                                                .offset(k as isize)
                                                    - *(*(*neb_atom_coordinates.offset(
                                                        (p - 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(j as isize))
                                                    .offset(k as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                } else if vp >= vi && vi <= vm || vp < vi && vi > vm {
                    'port_c_scope_19450: {
                        Dvmax = if fabs(vp - vi) > fabs(vm - vi) {
                            fabs(vp - vi)
                        } else {
                            fabs(vm - vi)
                        };
                        Dvmin = if fabs(vp - vi) < fabs(vm - vi) {
                            fabs(vp - vi)
                        } else {
                            fabs(vm - vi)
                        };
                        if vm <= vp {
                            'port_c_scope_19462: {
                                'port_c_scope_19577: {
                                    j = 1 as ::core::ffi::c_int;
                                    while j <= CGlobals::atomnum {
                                        'port_c_scope_19581: {
                                            'port_c_scope_19582: {
                                                k = 1 as ::core::ffi::c_int;
                                                while k <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_19586: {
                                                        *(*(*tangents.offset(p as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) = Dvmax
                                                            * (*(*(*neb_atom_coordinates.offset(
                                                                (p + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(j as isize))
                                                            .offset(k as isize)
                                                                - *(*(*neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                            + Dvmin
                                                                * (*(*(*neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize)
                                                                    - *(*(*neb_atom_coordinates
                                                                        .offset(
                                                                        (p - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize));
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                        } else {
                            'port_c_scope_19463: {
                                'port_c_scope_19464: {
                                    j = 1 as ::core::ffi::c_int;
                                    while j <= CGlobals::atomnum {
                                        'port_c_scope_19468: {
                                            'port_c_scope_19469: {
                                                k = 1 as ::core::ffi::c_int;
                                                while k <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_19473: {
                                                        *(*(*tangents.offset(p as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) = Dvmin
                                                            * (*(*(*neb_atom_coordinates.offset(
                                                                (p + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(j as isize))
                                                            .offset(k as isize)
                                                                - *(*(*neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                            + Dvmax
                                                                * (*(*(*neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize)
                                                                    - *(*(*neb_atom_coordinates
                                                                        .offset(
                                                                        (p - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize));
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
                    }
                } else {
                    'port_c_scope_19451: {
                        printf(b"unknown situation\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
                sum = 0.0f64;
                'port_c_scope_19330: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_19387: {
                            'port_c_scope_19388: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_19392: {
                                        sum += *(*(*tangents.offset(p as isize))
                                            .offset(j as isize))
                                        .offset(k as isize)
                                            * *(*(*tangents.offset(p as isize)).offset(j as isize))
                                                .offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                sum = 1.0f64 / sqrt(sum);
                'port_c_scope_19332: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_19336: {
                            'port_c_scope_19337: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_19341: {
                                        *(*(*tangents.offset(p as isize)).offset(j as isize))
                                            .offset(k as isize) *= sum;
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            p += 1;
        }
    }
    'port_c_scope_18788: {
        p = 1 as ::core::ffi::c_int;
        while p <= CGlobals::NEB_Num_Images {
            'port_c_scope_18932: {
                prod1 = 0.0f64;
                'port_c_scope_18934: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_19255: {
                            'port_c_scope_19256: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_19260: {
                                        prod1 += *(*(*neb_atom_coordinates.offset(p as isize))
                                            .offset(j as isize))
                                        .offset((k + 16 as ::core::ffi::c_int) as isize)
                                            * *(*(*tangents.offset(p as isize)).offset(j as isize))
                                                .offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                if CGlobals::neb_type_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_19171: {
                        'port_c_scope_19172: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum {
                                'port_c_scope_19176: {
                                    'port_c_scope_19177: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_19181: {
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(j as isize))
                                                .offset((k + 3 as ::core::ffi::c_int) as isize) =
                                                    *(*(*neb_atom_coordinates.offset(p as isize))
                                                        .offset(j as isize))
                                                    .offset(
                                                        (k + 16 as ::core::ffi::c_int) as isize,
                                                    ) - prod1
                                                        * *(*(*tangents.offset(p as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize);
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
                sconst = CGlobals::NEB_Spring_Const;
                dis1 = 0.0f64;
                'port_c_scope_18938: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_19100: {
                            'port_c_scope_19101: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_19105: {
                                        dif = *(*(*neb_atom_coordinates
                                            .offset((p + 1 as ::core::ffi::c_int) as isize))
                                        .offset(j as isize))
                                        .offset(k as isize)
                                            - *(*(*neb_atom_coordinates.offset(p as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                        dis1 += dif * dif;
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                dis1 = sqrt(dis1);
                dis2 = 0.0f64;
                'port_c_scope_18941: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_19023: {
                            'port_c_scope_19024: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_19028: {
                                        dif = *(*(*neb_atom_coordinates.offset(p as isize))
                                            .offset(j as isize))
                                        .offset(k as isize)
                                            - *(*(*neb_atom_coordinates
                                                .offset((p - 1 as ::core::ffi::c_int) as isize))
                                            .offset(j as isize))
                                            .offset(k as isize);
                                        dis2 += dif * dif;
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                dis2 = sqrt(dis2);
                'port_c_scope_18943: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_18947: {
                            'port_c_scope_18948: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_18952: {
                                        *(*(*neb_atom_coordinates.offset(p as isize))
                                            .offset(j as isize))
                                        .offset((k + 3 as ::core::ffi::c_int) as isize) += -sconst
                                            * (dis1 - dis2)
                                            * *(*(*tangents.offset(p as isize)).offset(j as isize))
                                                .offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            p += 1;
        }
    }
    'port_c_scope_18789: {
        p = 1 as ::core::ffi::c_int;
        while p <= CGlobals::NEB_Num_Images {
            'port_c_scope_18861: {
                'port_c_scope_18862: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= CGlobals::atomnum {
                        'port_c_scope_18866: {
                            'port_c_scope_18867: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_18871: {
                                        if *(*CGlobals::atomFixedXYZ.offset(j as isize))
                                            .offset(k as isize)
                                            == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_18874: {
                                                *(*(*neb_atom_coordinates.offset(p as isize))
                                                    .offset(j as isize))
                                                .offset((k + 3 as ::core::ffi::c_int) as isize) =
                                                    0.0f64;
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
            p += 1;
        }
    }
    'port_c_scope_18790: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_18802: {
                'port_c_scope_18803: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_18819: {
                            free(*(*tangents.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*tangents.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tangents as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn generate_input_files(
    mut file: *mut ::core::ffi::c_char,
    mut iter: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut restart_flag: ::core::ffi::c_int = 0;
    let mut fixed_flag: ::core::ffi::c_int = 0;
    let mut unit_flag: ::core::ffi::c_int = 0;
    let mut level_flag: ::core::ffi::c_int = 0;
    let mut c1: ::core::ffi::c_double = 0.;
    let mut c2: ::core::ffi::c_double = 0.;
    let mut c3: ::core::ffi::c_double = 0.;
    let mut tmpxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut st: [::core::ffi::c_char; 800] = [0; 800];
    let mut st1: [::core::ffi::c_char; 800] = [0; 800];
    let mut rm_operate: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname1: [::core::ffi::c_char; 500] = [0; 500];
    let mut fname2: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut tp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::MPI_COMM_WORLD1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    if input_open(file) == 0 as ::core::ffi::c_int {
        'port_c_scope_22126: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_string(
        b"System.CurrrentDirectory\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        b"./\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"System.Name\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_close();
    if myid == Host_ID {
        'port_c_scope_20989: {
            'port_c_scope_20990: {
                p = 0 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int {
                    'port_c_scope_20994: {
                        restart_flag = 0 as ::core::ffi::c_int;
                        fixed_flag = 0 as ::core::ffi::c_int;
                        unit_flag = 0 as ::core::ffi::c_int;
                        level_flag = 0 as ::core::ffi::c_int;
                        sprintf(
                            &raw mut fname1 as *mut ::core::ffi::c_char,
                            b"%s_%i\0" as *const u8 as *const ::core::ffi::c_char,
                            file,
                            p,
                        );
                        fp1 = fopen(
                            &raw mut fname1 as *mut ::core::ffi::c_char,
                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fseek(fp1, 0 as ::core::ffi::c_long, SEEK_END);
                        fp2 = fopen(file, b"r\0" as *const u8 as *const ::core::ffi::c_char)
                            as *mut FILE;
                        if !fp2.is_null() {
                            'port_c_scope_21151: {
                                while !fgets(
                                    &raw mut st as *mut ::core::ffi::c_char,
                                    800 as ::core::ffi::c_int,
                                    fp2,
                                )
                                .is_null()
                                {
                                    'port_c_scope_21161: {
                                        string_tolower(
                                            &raw mut st as *mut ::core::ffi::c_char,
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                        );
                                        if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"<atoms.speciesandcoordinates\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            28 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21165: {
                                                fprintf(
                                                    fp1,
                                                    b"%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                );
                                                'port_c_scope_21432: {
                                                    i = 1 as ::core::ffi::c_int;
                                                    while i <= CGlobals::atomnum {
                                                        'port_c_scope_21436: {
                                                            fgets(
                                                                &raw mut st
                                                                    as *mut ::core::ffi::c_char,
                                                                800 as ::core::ffi::c_int,
                                                                fp2,
                                                            );
                                                            string_tolower(
                                                                &raw mut st
                                                                    as *mut ::core::ffi::c_char,
                                                                &raw mut st1
                                                                    as *mut ::core::ffi::c_char,
                                                            );
                                                            tp = strtok(
                                                                &raw mut st
                                                                    as *mut ::core::ffi::c_char,
                                                                b" \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                            if !tp.is_null() {
                                                                fprintf(
                                                                    fp1,
                                                                    b"%4s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    tp,
                                                                );
                                                            }
                                                            tp = strtok(
                                                                ::core::ptr::null_mut::<
                                                                    ::core::ffi::c_char,
                                                                >(
                                                                ),
                                                                b" \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                            if !tp.is_null() {
                                                                fprintf(
                                                                    fp1,
                                                                    b" %4s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    tp,
                                                                );
                                                            }
                                                            if CGlobals::coordinates_unit
                                                                == 0 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_21485: {
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize) * BohrR,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(2 as ::core::ffi::c_int as isize) * BohrR,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(3 as ::core::ffi::c_int as isize) * BohrR,
                                                                    );
                                                                }
                                                            } else if CGlobals::coordinates_unit
                                                                == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_21488: {
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize),
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(2 as ::core::ffi::c_int as isize),
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(3 as ::core::ffi::c_int as isize),
                                                                    );
                                                                }
                                                            } else if CGlobals::coordinates_unit
                                                                == 2 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_21491: {
                                                                    tmpxyz[1 as ::core::ffi::c_int
                                                                        as usize] =
                                                                        *(*(*CGlobals::neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                        .offset(i as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) - CGlobals::Grid_Origin[1
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                    tmpxyz[2 as ::core::ffi::c_int
                                                                        as usize] =
                                                                        *(*(*CGlobals::neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                        .offset(i as isize))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) - CGlobals::Grid_Origin[2
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                    tmpxyz[3 as ::core::ffi::c_int
                                                                        as usize] =
                                                                        *(*(*CGlobals::neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                        .offset(i as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) - CGlobals::Grid_Origin[3
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                    c1 = Dot_Product(
                                                                        &raw mut tmpxyz as *mut ::core::ffi::c_double,
                                                                        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                                                            .offset(1 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_double,
                                                                    ) * 0.5f64 / PI;
                                                                    c2 = Dot_Product(
                                                                        &raw mut tmpxyz as *mut ::core::ffi::c_double,
                                                                        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                                                            .offset(2 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_double,
                                                                    ) * 0.5f64 / PI;
                                                                    c3 = Dot_Product(
                                                                        &raw mut tmpxyz as *mut ::core::ffi::c_double,
                                                                        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                                                            .offset(3 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_double,
                                                                    ) * 0.5f64 / PI;
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        c1,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        c2,
                                                                    );
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"  %18.14f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        c3,
                                                                    );
                                                                }
                                                            }
                                                            while !tp.is_null() {
                                                                'port_c_scope_21446: {
                                                                    tp = strtok(
                                                                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                                                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    if !tp.is_null() {
                                                                        fprintf(
                                                                            fp1,
                                                                            b"     %s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            tp,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        } else if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"scf.restart\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            11 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                            && iter == 1 as ::core::ffi::c_int
                                            && CGlobals::Scf_RestartFromFile
                                                == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21168: {
                                                fprintf(
                                                    fp1,
                                                    b"scf.restart    off\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                restart_flag = 1 as ::core::ffi::c_int;
                                            }
                                        } else if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"scf.restart\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            11 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                            && iter == 1 as ::core::ffi::c_int
                                            && CGlobals::Scf_RestartFromFile
                                                == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21171: {
                                                fprintf(
                                                    fp1,
                                                    b"scf.restart    on\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                restart_flag = 1 as ::core::ffi::c_int;
                                            }
                                        } else if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"scf.restart\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            11 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                            && iter != 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21174: {
                                                fprintf(
                                                    fp1,
                                                    b"scf.restart    on\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                restart_flag = 1 as ::core::ffi::c_int;
                                            }
                                        } else if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"scf.fixed.grid\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            14 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21177: {
                                                fprintf(
                                                    fp1,
                                                    b"%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                );
                                                fixed_flag = 1 as ::core::ffi::c_int;
                                            }
                                        } else if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"system.name\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            11 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21180: {
                                                fprintf(
                                                    fp1,
                                                    b"System.Name                   %s_%i\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filename
                                                        as *mut ::core::ffi::c_char,
                                                    p,
                                                );
                                            }
                                        } else if strncmp(
                                            &raw mut st1 as *mut ::core::ffi::c_char,
                                            b"level.of.stdout\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            15 as size_t,
                                        ) == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21183: {
                                                let mut flag: ::core::ffi::c_int =
                                                    -(1 as ::core::ffi::c_int);
                                                if numprocs == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_21217: {
                                                        flag = 1 as ::core::ffi::c_int;
                                                    }
                                                } else if CGlobals::PN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_21220: {
                                                        if p <= CGlobals::NEB_Num_Images / numprocs
                                                        {
                                                            flag = 1 as ::core::ffi::c_int;
                                                        }
                                                        if p == 1 as ::core::ffi::c_int {
                                                            flag = 1 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                } else if CGlobals::PN != 0 as ::core::ffi::c_int {
                                                    'port_c_scope_21223: {
                                                        if p <= CGlobals::NEB_Num_Images
                                                            / CGlobals::PN
                                                        {
                                                            flag = 1 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                }
                                                fprintf(
                                                    fp1,
                                                    b"level.of.stdout                   %d\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    flag,
                                                );
                                                level_flag = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_21184: {
                                                fprintf(
                                                    fp1,
                                                    b"%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut st as *mut ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                    }
                                }
                                fclose(fp2);
                            }
                        }
                        if restart_flag == 0 as ::core::ffi::c_int
                            && iter == 1 as ::core::ffi::c_int
                        {
                            'port_c_scope_21112: {
                                fprintf(
                                    fp1,
                                    b"\n\nscf.restart    off\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        } else if restart_flag == 0 as ::core::ffi::c_int
                            && iter != 1 as ::core::ffi::c_int
                        {
                            'port_c_scope_21115: {
                                fprintf(
                                    fp1,
                                    b"\n\nscf.restart    on\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        }
                        if fixed_flag == 0 as ::core::ffi::c_int
                            && 1 as ::core::ffi::c_int <= p
                            && p <= CGlobals::NEB_Num_Images
                            && (1 as ::core::ffi::c_int) < iter
                        {
                            'port_c_scope_21055: {
                                fprintf(
                                    fp1,
                                    b"\n\nscf.fixed.grid   %18.14f  %18.14f  %18.14f\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    *(*CGlobals::All_Grid_Origin.offset(p as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::All_Grid_Origin.offset(p as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::All_Grid_Origin.offset(p as isize))
                                        .offset(3 as ::core::ffi::c_int as isize),
                                );
                            }
                        }
                        if level_flag == 0 as ::core::ffi::c_int && p <= 1 as ::core::ffi::c_int {
                            'port_c_scope_21015: {
                                fprintf(
                                    fp1,
                                    b"\n\nlevel.of.stdout        1\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        } else if level_flag == 0 as ::core::ffi::c_int
                            && (1 as ::core::ffi::c_int) < p
                        {
                            'port_c_scope_21018: {
                                fprintf(
                                    fp1,
                                    b"\n\nlevel.of.stdout        0\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        }
                        fclose(fp1);
                    }
                    p += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::MPI_COMM_WORLD1);
}
unsafe extern "C" fn read_input(mut file: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut SpinP_switch: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut itmp: ::core::ffi::c_int = 0;
    let mut unitvector_unit: ::core::ffi::c_int = 0;
    let mut unitvectors_flag: ::core::ffi::c_int = 0;
    let mut itmp1: ::core::ffi::c_int = 0;
    let mut itmp2: ::core::ffi::c_int = 0;
    let mut itmp3: ::core::ffi::c_int = 0;
    let mut itmp4: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut dtmp1: ::core::ffi::c_double = 0.;
    let mut dtmp2: ::core::ffi::c_double = 0.;
    let mut dtmp3: ::core::ffi::c_double = 0.;
    let mut dtmp4: ::core::ffi::c_double = 0.;
    let mut dtmp5: ::core::ffi::c_double = 0.;
    let mut dtmp6: ::core::ffi::c_double = 0.;
    let mut dtmp7: ::core::ffi::c_double = 0.;
    let mut dtmp8: ::core::ffi::c_double = 0.;
    let mut dtmp9: ::core::ffi::c_double = 0.;
    let mut tmpx: ::core::ffi::c_double = 0.;
    let mut tmpy: ::core::ffi::c_double = 0.;
    let mut tmpz: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dif: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut xc0: ::core::ffi::c_double = 0.;
    let mut yc0: ::core::ffi::c_double = 0.;
    let mut zc0: ::core::ffi::c_double = 0.;
    let mut xc1: ::core::ffi::c_double = 0.;
    let mut yc1: ::core::ffi::c_double = 0.;
    let mut zc1: ::core::ffi::c_double = 0.;
    let mut xc: ::core::ffi::c_double = 0.;
    let mut yc: ::core::ffi::c_double = 0.;
    let mut zc: ::core::ffi::c_double = 0.;
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut CellV: ::core::ffi::c_double = 0.;
    let mut Species: [::core::ffi::c_char; 100] = [0; 100];
    let mut OrbPol: [::core::ffi::c_char; 100] = [0; 100];
    let mut buf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut keyword: [::core::ffi::c_char; 500] = [0; 500];
    let mut i_vec: [::core::ffi::c_int; 40] = [0; 40];
    let mut r_vec: [::core::ffi::c_double; 40] = [0.; 40];
    let mut s_vec: [*mut ::core::ffi::c_char; 40] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 40];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_size(CGlobals::MPI_COMM_WORLD1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid);
    if input_open(file) == 0 as ::core::ffi::c_int {
        'port_c_scope_31943: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_string(
        b"System.CurrrentDirectory\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        b"./\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"System.Name\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    sprintf(
        &raw mut CGlobals::system_name as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
    );
    input_int(
        b"MD.NEB.Number.Images\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::NEB_Num_Images,
        10 as ::core::ffi::c_int,
    );
    input_double(
        b"MD.NEB.Spring.Const\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::NEB_Spring_Const,
        0.4f64,
    );
    input_int(
        b"MD.maxIter\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_IterNumber,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"MD.NEB.Parallel.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::PN,
        0 as ::core::ffi::c_int,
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
        &raw mut SpinP_switch,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_int(
        b"Atoms.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::atomnum,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"Species.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SpeciesNum,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"MD.Opt.DIIS.History\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::M_GDIIS_HISTORY,
        3 as ::core::ffi::c_int,
    );
    allocate_arrays();
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"Atoms.UnitVectors.Unit\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut unitvector_unit,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    unitvectors_flag = 0 as ::core::ffi::c_int;
    fp = input_find(b"<Atoms.Unitvectors\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_30457: {
            unitvectors_flag = 1 as ::core::ffi::c_int;
            'port_c_scope_30459: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_30574: {
                        fscanf(
                            fp,
                            b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (&raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(b"Atoms.Unitvectors>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_30544: {
                    if myid == Host_ID {
                        'port_c_scope_30556: {
                            printf(
                                b"Format error for Atoms.Unitvectors\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if unitvector_unit == 0 as ::core::ffi::c_int {
                'port_c_scope_30463: {
                    'port_c_scope_30464: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_30468: {
                                CGlobals::tv[i as usize][1 as ::core::ffi::c_int as usize] =
                                    CGlobals::tv[i as usize][1 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::tv[i as usize][2 as ::core::ffi::c_int as usize] =
                                    CGlobals::tv[i as usize][2 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::tv[i as usize][3 as ::core::ffi::c_int as usize] =
                                    CGlobals::tv[i as usize][3 as ::core::ffi::c_int as usize]
                                        / BohrR;
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    if unitvectors_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_30423: {
            if myid == Host_ID {
                'port_c_scope_30435: {
                    printf(
                        b"A common unit cell for two terminal structures has to be specified.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    r_vec[0 as ::core::ffi::c_int as usize] = 1.0e+9f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 1.0e+9f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 1.0e+9f64;
    input_doublev(
        b"scf.fixed.grid\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::scf_fixed_origin as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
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
    fp = input_find(b"<Atoms.SpeciesAndCoordinates\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_29752: {
            'port_c_scope_29753: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_29861: {
                        fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
                        if SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_29896: {
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%i %s %lf %lf %lf %lf %lf %lf %lf %lf %lf %d %s\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                    (*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    &raw mut dtmp1,
                                    &raw mut dtmp2,
                                    &raw mut dtmp3,
                                    &raw mut dtmp4,
                                    &raw mut dtmp5,
                                    &raw mut dtmp6,
                                    &raw mut itmp2,
                                    &raw mut OrbPol as *mut ::core::ffi::c_char,
                                );
                            }
                        } else {
                            'port_c_scope_29897: {
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%i %s %lf %lf %lf %lf %lf %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                    (*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    &raw mut dtmp1,
                                    &raw mut dtmp2,
                                    &raw mut OrbPol as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                        if i != j {
                            'port_c_scope_29866: {
                                if myid == Host_ID {
                                    'port_c_scope_29878: {
                                        printf(
                                            b"Format error of the sequential number %i in <Atoms.SpeciesAndCoordinates\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            j,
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
            ungetc('\n' as i32, fp);
            if input_last(
                b"Atoms.SpeciesAndCoordinates>\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                'port_c_scope_29818: {
                    if myid == Host_ID {
                        'port_c_scope_29830: {
                            printf(
                                b"Format error for Atoms.SpeciesAndCoordinates\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::coordinates_unit == 0 as ::core::ffi::c_int {
                'port_c_scope_29758: {
                    'port_c_scope_29759: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_29763: {
                                *(*(*CGlobals::neb_atom_coordinates
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize) /= BohrR;
                                *(*(*CGlobals::neb_atom_coordinates
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize) /= BohrR;
                                *(*(*CGlobals::neb_atom_coordinates
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize) /= BohrR;
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    if CGlobals::coordinates_unit == 2 as ::core::ffi::c_int {
        'port_c_scope_29159: {
            'port_c_scope_29160: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_29518: {
                        'port_c_scope_29519: {
                            k = 1 as ::core::ffi::c_int;
                            while k <= 3 as ::core::ffi::c_int {
                                'port_c_scope_29523: {
                                    itmp = *(*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(k as isize)
                                        as ::core::ffi::c_int;
                                    if 1.0f64
                                        < *(*(*CGlobals::neb_atom_coordinates
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .offset(k as isize)
                                    {
                                        'port_c_scope_29527: {
                                            *(*(*CGlobals::neb_atom_coordinates
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                            .offset(k as isize) =
                                                *(*(*CGlobals::neb_atom_coordinates
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(k as isize)
                                                    - itmp as ::core::ffi::c_double;
                                            if myid == Host_ID {
                                                'port_c_scope_29630: {
                                                    if k == 1 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of a-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 2 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of b-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 3 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of c-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    } else if *(*(*CGlobals::neb_atom_coordinates
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize))
                                    .offset(k as isize)
                                        < 0.0f64
                                    {
                                        'port_c_scope_29530: {
                                            *(*(*CGlobals::neb_atom_coordinates
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                            .offset(k as isize) =
                                                *(*(*CGlobals::neb_atom_coordinates
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(k as isize)
                                                    + (abs(itmp) + 1 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_double;
                                            if myid == Host_ID {
                                                'port_c_scope_29534: {
                                                    if k == 1 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of a-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 2 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of b-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 3 as ::core::ffi::c_int {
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
                'port_c_scope_29434: {
                    CGlobals::scf_fixed_origin[0 as ::core::ffi::c_int as usize] = 0.0f64;
                    CGlobals::scf_fixed_origin[1 as ::core::ffi::c_int as usize] = 0.0f64;
                    CGlobals::scf_fixed_origin[2 as ::core::ffi::c_int as usize] = 0.0f64;
                    tmpx = 0.0f64;
                    tmpy = 0.0f64;
                    tmpz = 0.0f64;
                }
            } else {
                'port_c_scope_29435: {
                    tmpx = CGlobals::scf_fixed_origin[0 as ::core::ffi::c_int as usize];
                    tmpy = CGlobals::scf_fixed_origin[1 as ::core::ffi::c_int as usize];
                    tmpz = CGlobals::scf_fixed_origin[2 as ::core::ffi::c_int as usize];
                }
            }
            'port_c_scope_29162: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_29166: {
                        x = *(*(*CGlobals::neb_atom_coordinates
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + tmpx;
                        y = *(*(*CGlobals::neb_atom_coordinates
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + tmpy;
                        z = *(*(*CGlobals::neb_atom_coordinates
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + tmpz;
                        *(*(*CGlobals::neb_atom_coordinates
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize) = x;
                        *(*(*CGlobals::neb_atom_coordinates
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize) = y;
                        *(*(*CGlobals::neb_atom_coordinates
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(i as isize))
                        .offset(3 as ::core::ffi::c_int as isize) = z;
                    }
                    i += 1;
                }
            }
        }
    }
    fp = input_find(
        b"<NEB.Atoms.SpeciesAndCoordinates\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !fp.is_null() {
        'port_c_scope_28840: {
            'port_c_scope_28841: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_28952: {
                        fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
                        if SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_28987: {
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%i %s %lf %lf %lf %lf %lf %lf %lf %lf %lf %d %s\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    &raw mut dtmp1,
                                    &raw mut dtmp2,
                                    &raw mut dtmp3,
                                    &raw mut dtmp4,
                                    &raw mut dtmp5,
                                    &raw mut dtmp6,
                                    &raw mut itmp2,
                                    &raw mut OrbPol as *mut ::core::ffi::c_char,
                                );
                            }
                        } else {
                            'port_c_scope_28988: {
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%i %s %lf %lf %lf %lf %lf %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    &raw mut dtmp1,
                                    &raw mut dtmp2,
                                    &raw mut OrbPol as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                        if i != j {
                            'port_c_scope_28957: {
                                if myid == Host_ID {
                                    'port_c_scope_28969: {
                                        printf(
                                            b"Format error of the sequential number %i in <NEB.Atoms.SpeciesAndCoordinates\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            j,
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
            ungetc('\n' as i32, fp);
            if input_last(
                b"NEB.Atoms.SpeciesAndCoordinates>\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                'port_c_scope_28915: {
                    if myid == Host_ID {
                        'port_c_scope_28927: {
                            printf(
                                b"Format error for NEB.Atoms.SpeciesAndCoordinates\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::coordinates_unit == 0 as ::core::ffi::c_int {
                'port_c_scope_28846: {
                    'port_c_scope_28847: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_28851: {
                                *(*(*CGlobals::neb_atom_coordinates.offset(
                                    (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                                ))
                                .offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize) /= BohrR;
                                *(*(*CGlobals::neb_atom_coordinates.offset(
                                    (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                                ))
                                .offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize) /= BohrR;
                                *(*(*CGlobals::neb_atom_coordinates.offset(
                                    (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                                ))
                                .offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize) /= BohrR;
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    if CGlobals::coordinates_unit == 2 as ::core::ffi::c_int {
        'port_c_scope_28189: {
            'port_c_scope_28190: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_28584: {
                        'port_c_scope_28585: {
                            k = 1 as ::core::ffi::c_int;
                            while k <= 3 as ::core::ffi::c_int {
                                'port_c_scope_28589: {
                                    itmp = *(*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(k as isize)
                                        as ::core::ffi::c_int;
                                    if 1.0f64
                                        < *(*(*CGlobals::neb_atom_coordinates.offset(
                                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .offset(i as isize))
                                        .offset(k as isize)
                                    {
                                        'port_c_scope_28593: {
                                            *(*(*CGlobals::neb_atom_coordinates.offset(
                                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .offset(i as isize))
                                            .offset(k as isize) =
                                                *(*(*CGlobals::neb_atom_coordinates.offset(
                                                    (CGlobals::NEB_Num_Images
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(i as isize))
                                                .offset(k as isize)
                                                    - itmp as ::core::ffi::c_double;
                                            if myid == Host_ID {
                                                'port_c_scope_28706: {
                                                    if k == 1 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of a-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 2 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of b-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 3 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of c-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    } else if *(*(*CGlobals::neb_atom_coordinates.offset(
                                        (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i as isize))
                                    .offset(k as isize)
                                        < 0.0f64
                                    {
                                        'port_c_scope_28596: {
                                            *(*(*CGlobals::neb_atom_coordinates.offset(
                                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .offset(i as isize))
                                            .offset(k as isize) =
                                                *(*(*CGlobals::neb_atom_coordinates.offset(
                                                    (CGlobals::NEB_Num_Images
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(i as isize))
                                                .offset(k as isize)
                                                    + (abs(itmp) + 1 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_double;
                                            if myid == Host_ID {
                                                'port_c_scope_28600: {
                                                    if k == 1 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of a-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 2 as ::core::ffi::c_int {
                                                        printf(
                                                            b"The fractional coordinate of b-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            i,
                                                        );
                                                    }
                                                    if k == 3 as ::core::ffi::c_int {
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
                'port_c_scope_28500: {
                    CGlobals::scf_fixed_origin[0 as ::core::ffi::c_int as usize] = 0.0f64;
                    CGlobals::scf_fixed_origin[1 as ::core::ffi::c_int as usize] = 0.0f64;
                    CGlobals::scf_fixed_origin[2 as ::core::ffi::c_int as usize] = 0.0f64;
                    tmpx = 0.0f64;
                    tmpy = 0.0f64;
                    tmpz = 0.0f64;
                }
            } else {
                'port_c_scope_28501: {
                    tmpx = CGlobals::scf_fixed_origin[0 as ::core::ffi::c_int as usize];
                    tmpy = CGlobals::scf_fixed_origin[1 as ::core::ffi::c_int as usize];
                    tmpz = CGlobals::scf_fixed_origin[2 as ::core::ffi::c_int as usize];
                }
            }
            'port_c_scope_28192: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_28196: {
                        x = *(*(*CGlobals::neb_atom_coordinates.offset(
                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates.offset(
                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates.offset(
                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(i as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + tmpx;
                        y = *(*(*CGlobals::neb_atom_coordinates.offset(
                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates.offset(
                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates.offset(
                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(i as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + tmpy;
                        z = *(*(*CGlobals::neb_atom_coordinates.offset(
                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates.offset(
                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + *(*(*CGlobals::neb_atom_coordinates.offset(
                                (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(i as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + tmpz;
                        *(*(*CGlobals::neb_atom_coordinates.offset(
                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize) = x;
                        *(*(*CGlobals::neb_atom_coordinates.offset(
                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize) = y;
                        *(*(*CGlobals::neb_atom_coordinates.offset(
                            (CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(i as isize))
                        .offset(3 as ::core::ffi::c_int as isize) = z;
                    }
                    i += 1;
                }
            }
        }
    }
    input_logical(
        b"scf.restart\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Scf_RestartFromFile,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::Scf_RestartFromFile != 0 {
        'port_c_scope_27064: {
            'port_c_scope_27181: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_27185: {
                        sprintf(
                            &raw mut keyword as *mut ::core::ffi::c_char,
                            b"<NEB%d.Atoms.SpeciesAndCoordinates\0" as *const u8
                                as *const ::core::ffi::c_char,
                            p,
                        );
                        fp = input_find(&raw mut keyword as *mut ::core::ffi::c_char);
                        if !fp.is_null() {
                            'port_c_scope_27189: {
                                'port_c_scope_27190: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= CGlobals::atomnum {
                                        'port_c_scope_27944: {
                                            fgets(
                                                &raw mut buf as *mut ::core::ffi::c_char,
                                                MAXBUF,
                                                fp,
                                            );
                                            if SpinP_switch == 3 as ::core::ffi::c_int {
                                                'port_c_scope_27980: {
                                                    sscanf(
                                                        &raw mut buf as *mut ::core::ffi::c_char,
                                                        b"%i %s %lf %lf %lf %lf %lf %lf %lf %lf %lf %d %s\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        &raw mut j,
                                                        &raw mut Species as *mut ::core::ffi::c_char,
                                                        (*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                            .offset(i as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double,
                                                        (*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                            .offset(i as isize))
                                                            .offset(2 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double,
                                                        (*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                            .offset(i as isize))
                                                            .offset(3 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double,
                                                        &raw mut dtmp1,
                                                        &raw mut dtmp2,
                                                        &raw mut dtmp3,
                                                        &raw mut dtmp4,
                                                        &raw mut dtmp5,
                                                        &raw mut dtmp6,
                                                        &raw mut itmp2,
                                                        &raw mut OrbPol as *mut ::core::ffi::c_char,
                                                    );
                                                }
                                            } else {
                                                'port_c_scope_27981: {
                                                    sscanf(
                                                        &raw mut buf as *mut ::core::ffi::c_char,
                                                        b"%i %s %lf %lf %lf %lf %lf %s\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut j,
                                                        &raw mut Species
                                                            as *mut ::core::ffi::c_char,
                                                        (*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double,
                                                        (*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double,
                                                        (*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_double,
                                                        &raw mut dtmp1,
                                                        &raw mut dtmp2,
                                                        &raw mut OrbPol as *mut ::core::ffi::c_char,
                                                    );
                                                }
                                            }
                                            if i != j {
                                                'port_c_scope_27949: {
                                                    if myid == Host_ID {
                                                        'port_c_scope_27961: {
                                                            printf(
                                                                b"Format error of the sequential number %i in <NEB%i.Atoms.SpeciesAndCoordinates\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                j,
                                                                p,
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
                                ungetc('\n' as i32, fp);
                                sprintf(
                                    &raw mut keyword as *mut ::core::ffi::c_char,
                                    b"NEB%d.Atoms.SpeciesAndCoordinates>\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    p,
                                );
                                if input_last(&raw mut keyword as *mut ::core::ffi::c_char) == 0 {
                                    'port_c_scope_27894: {
                                        if myid == Host_ID {
                                            'port_c_scope_27906: {
                                                printf(
                                                    b"Format error for NEB%d.Atoms.SpeciesAndCoordinates\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    p,
                                                );
                                            }
                                        }
                                        MPI_Finalize();
                                        exit(0 as ::core::ffi::c_int);
                                    }
                                }
                                if CGlobals::coordinates_unit == 0 as ::core::ffi::c_int {
                                    'port_c_scope_27196: {
                                        'port_c_scope_27832: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= CGlobals::atomnum {
                                                'port_c_scope_27836: {
                                                    *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) /=
                                                        BohrR;
                                                    *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) /=
                                                        BohrR;
                                                    *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) /=
                                                        BohrR;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                } else if CGlobals::coordinates_unit == 2 as ::core::ffi::c_int {
                                    'port_c_scope_27199: {
                                        'port_c_scope_27200: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= CGlobals::atomnum {
                                                'port_c_scope_27576: {
                                                    'port_c_scope_27577: {
                                                        k = 1 as ::core::ffi::c_int;
                                                        while k <= 3 as ::core::ffi::c_int {
                                                            'port_c_scope_27581: {
                                                                itmp = *(*(*CGlobals::neb_atom_coordinates
                                                                    .offset(p as isize))
                                                                .offset(i as isize))
                                                                .offset(k as isize)
                                                                    as ::core::ffi::c_int;
                                                                if 1.0f64
                                                                    < *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                        .offset(i as isize))
                                                                        .offset(k as isize)
                                                                {
                                                                    'port_c_scope_27585: {
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(k as isize) = *(*(*CGlobals::neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(k as isize) - itmp as ::core::ffi::c_double;
                                                                        if myid == Host_ID {
                                                                            'port_c_scope_27701: {
                                                                                if k == 1 as ::core::ffi::c_int {
                                                                                    printf(
                                                                                        b"The fractional coordinate of a-axis for atom %d of the %d-th image was translated within the range (0 to 1).\n\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        i,
                                                                                        p,
                                                                                    );
                                                                                }
                                                                                if k == 2 as ::core::ffi::c_int {
                                                                                    printf(
                                                                                        b"The fractional coordinate of b-axis for atom %d of the %d-th image was translated within the range (0 to 1).\n\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        i,
                                                                                        p,
                                                                                    );
                                                                                }
                                                                                if k == 3 as ::core::ffi::c_int {
                                                                                    printf(
                                                                                        b"The fractional coordinate of c-axis for atom %d of the %d-th image was translated within the range (0 to 1).\n\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        i,
                                                                                        p,
                                                                                    );
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else if *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                    .offset(i as isize))
                                                                    .offset(k as isize) < 0.0f64
                                                                {
                                                                    'port_c_scope_27588: {
                                                                        *(*(*CGlobals::neb_atom_coordinates.offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(k as isize) = *(*(*CGlobals::neb_atom_coordinates
                                                                            .offset(p as isize))
                                                                            .offset(i as isize))
                                                                            .offset(k as isize)
                                                                            + (abs(itmp) + 1 as ::core::ffi::c_int)
                                                                                as ::core::ffi::c_double;
                                                                        if myid == Host_ID {
                                                                            'port_c_scope_27592: {
                                                                                if k == 1 as ::core::ffi::c_int {
                                                                                    printf(
                                                                                        b"The fractional coordinate of a-axis for atom %d of the %d-th image was translated within the range (0 to 1).\n\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        i,
                                                                                        p,
                                                                                    );
                                                                                }
                                                                                if k == 2 as ::core::ffi::c_int {
                                                                                    printf(
                                                                                        b"The fractional coordinate of b-axis for atom %d of the %d-th image was translated within the range (0 to 1).\n\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        i,
                                                                                        p,
                                                                                    );
                                                                                }
                                                                                if k == 3 as ::core::ffi::c_int {
                                                                                    printf(
                                                                                        b"The fractional coordinate of c-axis for atom %d of the %d-th image was translated within the range (0 to 1).\n\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        i,
                                                                                        p,
                                                                                    );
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
                                        if 1.0e+8f64
                                            < CGlobals::scf_fixed_origin
                                                [0 as ::core::ffi::c_int as usize]
                                            && 1.0e+8f64
                                                < CGlobals::scf_fixed_origin
                                                    [1 as ::core::ffi::c_int as usize]
                                            && 1.0e+8f64
                                                < CGlobals::scf_fixed_origin
                                                    [2 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_27492: {
                                                CGlobals::scf_fixed_origin
                                                    [0 as ::core::ffi::c_int as usize] = 0.0f64;
                                                CGlobals::scf_fixed_origin
                                                    [1 as ::core::ffi::c_int as usize] = 0.0f64;
                                                CGlobals::scf_fixed_origin
                                                    [2 as ::core::ffi::c_int as usize] = 0.0f64;
                                                tmpx = 0.0f64;
                                                tmpy = 0.0f64;
                                                tmpz = 0.0f64;
                                            }
                                        } else {
                                            'port_c_scope_27493: {
                                                tmpx = CGlobals::scf_fixed_origin
                                                    [0 as ::core::ffi::c_int as usize];
                                                tmpy = CGlobals::scf_fixed_origin
                                                    [1 as ::core::ffi::c_int as usize];
                                                tmpz = CGlobals::scf_fixed_origin
                                                    [2 as ::core::ffi::c_int as usize];
                                            }
                                        }
                                        'port_c_scope_27202: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= CGlobals::atomnum {
                                                'port_c_scope_27206: {
                                                    x = *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                        + *(*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                        + *(*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                        + tmpx;
                                                    y = *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                        + *(*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                        + *(*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                        + tmpy;
                                                    z = *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize]
                                                        + *(*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                        + *(*(*CGlobals::neb_atom_coordinates
                                                            .offset(p as isize))
                                                        .offset(i as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                        + tmpz;
                                                    *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) = x;
                                                    *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) = y;
                                                    *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(p as isize))
                                                    .offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) = z;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    p += 1;
                }
            }
        }
    } else {
        'port_c_scope_27065: {
            'port_c_scope_27066: {
                p = 1 as ::core::ffi::c_int;
                while p <= CGlobals::NEB_Num_Images {
                    'port_c_scope_27070: {
                        'port_c_scope_27071: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= CGlobals::atomnum {
                                'port_c_scope_27075: {
                                    'port_c_scope_27076: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_27080: {
                                                dif = *(*(*CGlobals::neb_atom_coordinates.offset(
                                                    (CGlobals::NEB_Num_Images
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(i as isize))
                                                .offset(j as isize)
                                                    - *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                *(*(*CGlobals::neb_atom_coordinates
                                                    .offset(p as isize))
                                                .offset(i as isize))
                                                .offset(j as isize) =
                                                    *(*(*CGlobals::neb_atom_coordinates
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        + dif * p as ::core::ffi::c_double
                                                            / (CGlobals::NEB_Num_Images
                                                                + 1 as ::core::ffi::c_int)
                                                                as ::core::ffi::c_double;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    p += 1;
                }
            }
        }
    }
    fp = input_find(b"<MD.Fixed.XYZ\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_26957: {
            'port_c_scope_26958: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_26996: {
                        fscanf(
                            fp,
                            b"%d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            (*CGlobals::atomFixedXYZ.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                            (*CGlobals::atomFixedXYZ.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                            (*CGlobals::atomFixedXYZ.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(b"MD.Fixed.XYZ>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_26961: {
                    if myid == Host_ID {
                        'port_c_scope_26973: {
                            printf(
                                b"Format error for MD.Fixed.XYZ\n\0" as *const u8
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
    input_close();
}
unsafe extern "C" fn allocate_arrays() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    CGlobals::neb_atom_coordinates = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_30683: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_31686: {
                let fresh12 = &raw mut *CGlobals::neb_atom_coordinates.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_31688: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_31692: {
                            let fresh13 = &raw mut *(*CGlobals::neb_atom_coordinates
                                .offset(i as isize))
                            .offset(j as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(20 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_31694: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 20 as ::core::ffi::c_int {
                                    *(*(*CGlobals::neb_atom_coordinates.offset(i as isize))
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
    CGlobals::tmp_neb_atom_coordinates = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_30685: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_31576: {
                let fresh14 = &raw mut *CGlobals::tmp_neb_atom_coordinates.offset(i as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_31578: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_31582: {
                            let fresh15 = &raw mut *(*CGlobals::tmp_neb_atom_coordinates
                                .offset(i as isize))
                            .offset(j as isize);
                            *fresh15 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(20 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_31584: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 20 as ::core::ffi::c_int {
                                    *(*(*CGlobals::neb_atom_coordinates.offset(i as isize))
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
    CGlobals::His_neb_atom_coordinates = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::M_GDIIS_HISTORY + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_30687: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::M_GDIIS_HISTORY + 2 as ::core::ffi::c_int {
            'port_c_scope_31417: {
                let fresh16 = &raw mut *CGlobals::His_neb_atom_coordinates.offset(m as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_31419: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
                        'port_c_scope_31423: {
                            let fresh17 = &raw mut *(*CGlobals::His_neb_atom_coordinates
                                .offset(m as isize))
                            .offset(i as isize);
                            *fresh17 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_31425: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                                    'port_c_scope_31429: {
                                        let fresh18 =
                                            &raw mut *(*(*CGlobals::His_neb_atom_coordinates
                                                .offset(m as isize))
                                            .offset(i as isize))
                                            .offset(j as isize);
                                        *fresh18 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(20 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_31431: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 20 as ::core::ffi::c_int {
                                                *(*(*(*CGlobals::His_neb_atom_coordinates
                                                    .offset(m as isize))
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
            m += 1;
        }
    }
    CGlobals::All_Grid_Origin = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_30689: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_31350: {
                let fresh19 = &raw mut *CGlobals::All_Grid_Origin.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_31352: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 4 as ::core::ffi::c_int {
                        *(*CGlobals::All_Grid_Origin.offset(i as isize)).offset(j as isize) =
                            0.0f64;
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::Tmp_Grid_Origin = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_30691: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_31282: {
                let fresh20 = &raw mut *CGlobals::Tmp_Grid_Origin.offset(i as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_31284: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 4 as ::core::ffi::c_int {
                        *(*CGlobals::Tmp_Grid_Origin.offset(i as isize)).offset(j as isize) =
                            0.0f64;
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::WhatSpecies_NEB = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::Spe_WhatAtom_NEB = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::SpeName_NEB = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_30695: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_31218: {
                let fresh21 = &raw mut *CGlobals::SpeName_NEB.offset(i as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(YOUSO10 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    CGlobals::InvHess = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_30697: {
        p1 = 0 as ::core::ffi::c_int;
        while p1 < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_30959: {
                let fresh22 = &raw mut *CGlobals::InvHess.offset(p1 as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_30961: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_30965: {
                            let fresh23 = &raw mut *(*CGlobals::InvHess.offset(p1 as isize))
                                .offset(i1 as isize);
                            *fresh23 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(4 as size_t),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_30967: {
                                j1 = 0 as ::core::ffi::c_int;
                                while j1 < 4 as ::core::ffi::c_int {
                                    'port_c_scope_30971: {
                                        let fresh24 = &raw mut *(*(*CGlobals::InvHess
                                            .offset(p1 as isize))
                                        .offset(i1 as isize))
                                        .offset(j1 as isize);
                                        *fresh24 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::NEB_Num_Images
                                                            + 2 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_30973: {
                                            p2 = 0 as ::core::ffi::c_int;
                                            while p2
                                                < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_30977: {
                                                    let fresh25 =
                                                        &raw mut *(*(*(*CGlobals::InvHess
                                                            .offset(p1 as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize))
                                                        .offset(p2 as isize);
                                                    *fresh25 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(
                                                                (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as size_t,
                                                            ),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_30979: {
                                                        i2 = 0 as ::core::ffi::c_int;
                                                        while i2
                                                            < CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_30983: {
                                                                let fresh26 =
                                                                    &raw mut *(*(*(*(*CGlobals::InvHess
                                                                        .offset(p1 as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(p2 as isize))
                                                                    .offset(i2 as isize);
                                                                *fresh26 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(4 as size_t),
                                                                )
                                                                    as *mut ::core::ffi::c_double;
                                                                'port_c_scope_30985: {
                                                                    j2 = 0 as ::core::ffi::c_int;
                                                                    while j2
                                                                        < 4 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_30989: {
                                                                            *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize)).offset(i1 as isize))
                                                                                .offset(j1 as isize))
                                                                                .offset(p2 as isize))
                                                                                .offset(i2 as isize))
                                                                                .offset(j2 as isize) = 0.0f64;
                                                                        }
                                                                        j2 += 1;
                                                                    }
                                                                }
                                                            }
                                                            i2 += 1;
                                                        }
                                                    }
                                                }
                                                p2 += 1;
                                            }
                                        }
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
            }
            p1 += 1;
        }
    }
    'port_c_scope_30698: {
        p1 = 1 as ::core::ffi::c_int;
        while p1 <= CGlobals::NEB_Num_Images {
            'port_c_scope_30894: {
                'port_c_scope_30895: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= CGlobals::atomnum {
                        'port_c_scope_30899: {
                            'port_c_scope_30900: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_30904: {
                                        *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize))
                                            .offset(i1 as isize))
                                        .offset(j1 as isize))
                                        .offset(p1 as isize))
                                        .offset(i1 as isize))
                                        .offset(j1 as isize) = 1.0f64;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
            }
            p1 += 1;
        }
    }
    CGlobals::Vec0 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_30700: {
        p1 = 0 as ::core::ffi::c_int;
        while p1 < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_30781: {
                let fresh27 = &raw mut *CGlobals::Vec0.offset(p1 as isize);
                *fresh27 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_30783: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_30787: {
                            let fresh28 =
                                &raw mut *(*CGlobals::Vec0.offset(p1 as isize)).offset(i1 as isize);
                            *fresh28 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(4 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_30789: {
                                j1 = 0 as ::core::ffi::c_int;
                                while j1 < 4 as ::core::ffi::c_int {
                                    *(*(*CGlobals::Vec0.offset(p1 as isize)).offset(i1 as isize))
                                        .offset(j1 as isize) = 0.0f64;
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
            }
            p1 += 1;
        }
    }
    CGlobals::atomFixedXYZ = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_30702: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_30706: {
                let fresh29 = &raw mut *CGlobals::atomFixedXYZ.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_int;
                *(*CGlobals::atomFixedXYZ.offset(i as isize))
                    .offset(1 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                *(*CGlobals::atomFixedXYZ.offset(i as isize))
                    .offset(2 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                *(*CGlobals::atomFixedXYZ.offset(i as isize))
                    .offset(3 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn free_arrays() {
    let mut m: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    'port_c_scope_11713: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_12296: {
                'port_c_scope_12297: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_12312: {
                            free(
                                *(*CGlobals::neb_atom_coordinates.offset(i as isize))
                                    .offset(j as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::neb_atom_coordinates.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::neb_atom_coordinates as *mut ::core::ffi::c_void);
    'port_c_scope_11715: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_12232: {
                'port_c_scope_12233: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_12248: {
                            free(
                                *(*CGlobals::tmp_neb_atom_coordinates.offset(i as isize))
                                    .offset(j as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::tmp_neb_atom_coordinates.offset(i as isize)
                    as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::tmp_neb_atom_coordinates as *mut ::core::ffi::c_void);
    'port_c_scope_11717: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::M_GDIIS_HISTORY + 2 as ::core::ffi::c_int {
            'port_c_scope_12131: {
                'port_c_scope_12132: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
                        'port_c_scope_12148: {
                            'port_c_scope_12149: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                                    'port_c_scope_12168: {
                                        free(
                                            *(*(*CGlobals::His_neb_atom_coordinates
                                                .offset(m as isize))
                                            .offset(i as isize))
                                            .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(
                                *(*CGlobals::His_neb_atom_coordinates.offset(m as isize))
                                    .offset(i as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        i += 1;
                    }
                }
                free(*CGlobals::His_neb_atom_coordinates.offset(m as isize)
                    as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(CGlobals::His_neb_atom_coordinates as *mut ::core::ffi::c_void);
    'port_c_scope_11719: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_12098: {
                free(*CGlobals::All_Grid_Origin.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::All_Grid_Origin as *mut ::core::ffi::c_void);
    'port_c_scope_11721: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_12065: {
                free(*CGlobals::Tmp_Grid_Origin.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Tmp_Grid_Origin as *mut ::core::ffi::c_void);
    free(CGlobals::WhatSpecies_NEB as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_WhatAtom_NEB as *mut ::core::ffi::c_void);
    'port_c_scope_11725: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_12021: {
                free(*CGlobals::SpeName_NEB.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeName_NEB as *mut ::core::ffi::c_void);
    'port_c_scope_11727: {
        p1 = 0 as ::core::ffi::c_int;
        while p1 < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_11841: {
                'port_c_scope_11842: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_11857: {
                            'port_c_scope_11858: {
                                j1 = 0 as ::core::ffi::c_int;
                                while j1 < 4 as ::core::ffi::c_int {
                                    'port_c_scope_11877: {
                                        'port_c_scope_11878: {
                                            p2 = 0 as ::core::ffi::c_int;
                                            while p2
                                                < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_11902: {
                                                    'port_c_scope_11903: {
                                                        i2 = 0 as ::core::ffi::c_int;
                                                        while i2
                                                            < CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_11931: {
                                                                free(
                                                                    *(*(*(*(*CGlobals::InvHess
                                                                        .offset(p1 as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(p2 as isize))
                                                                    .offset(i2 as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            i2 += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*CGlobals::InvHess
                                                            .offset(p1 as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize))
                                                        .offset(p2 as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                p2 += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::InvHess.offset(p1 as isize))
                                                .offset(i1 as isize))
                                            .offset(j1 as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j1 += 1;
                                }
                            }
                            free(
                                *(*CGlobals::InvHess.offset(p1 as isize)).offset(i1 as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        i1 += 1;
                    }
                }
                free(*CGlobals::InvHess.offset(p1 as isize) as *mut ::core::ffi::c_void);
            }
            p1 += 1;
        }
    }
    free(CGlobals::InvHess as *mut ::core::ffi::c_void);
    'port_c_scope_11729: {
        p1 = 0 as ::core::ffi::c_int;
        while p1 < CGlobals::NEB_Num_Images + 2 as ::core::ffi::c_int {
            'port_c_scope_11775: {
                'port_c_scope_11776: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_11792: {
                            free(*(*CGlobals::Vec0.offset(p1 as isize)).offset(i1 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i1 += 1;
                    }
                }
                free(*CGlobals::Vec0.offset(p1 as isize) as *mut ::core::ffi::c_void);
            }
            p1 += 1;
        }
    }
    free(CGlobals::Vec0 as *mut ::core::ffi::c_void);
    'port_c_scope_11731: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_11744: {
                free(*CGlobals::atomFixedXYZ.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::atomFixedXYZ as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Estimate_Initial_Hessian() {
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut Hessian: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut invHessian: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_34864: {
        p1 = 1 as ::core::ffi::c_int;
        while p1 <= CGlobals::NEB_Num_Images {
            'port_c_scope_37919: {
                'port_c_scope_37920: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= CGlobals::atomnum {
                        'port_c_scope_37924: {
                            'port_c_scope_37925: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_37929: {
                                        'port_c_scope_37930: {
                                            p2 = 1 as ::core::ffi::c_int;
                                            while p2 <= CGlobals::NEB_Num_Images {
                                                'port_c_scope_37963: {
                                                    'port_c_scope_37964: {
                                                        i2 = 1 as ::core::ffi::c_int;
                                                        while i2 <= CGlobals::atomnum {
                                                            'port_c_scope_37968: {
                                                                'port_c_scope_37969: {
                                                                    j2 = 1 as ::core::ffi::c_int;
                                                                    while j2
                                                                        <= 3 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_37973: {
                                                                            *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize)).offset(i1 as isize))
                                                                                .offset(j1 as isize))
                                                                                .offset(p2 as isize))
                                                                                .offset(i2 as isize))
                                                                                .offset(j2 as isize) = 0.0f64;
                                                                        }
                                                                        j2 += 1;
                                                                    }
                                                                }
                                                            }
                                                            i2 += 1;
                                                        }
                                                    }
                                                }
                                                p2 += 1;
                                            }
                                        }
                                        *(*(*(*(*(*CGlobals::InvHess.offset(p1 as isize))
                                            .offset(i1 as isize))
                                        .offset(j1 as isize))
                                        .offset(p1 as isize))
                                        .offset(i1 as isize))
                                        .offset(j1 as isize) = 0.0f64;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
            }
            p1 += 1;
        }
    }
    Hessian = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_34866: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int {
            'port_c_scope_37865: {
                let fresh30 = &raw mut *Hessian.offset(i as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int)
                            as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    invHessian = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_34868: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int {
            'port_c_scope_37811: {
                let fresh31 = &raw mut *invHessian.offset(i as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int)
                            as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::Initial_Hessian_flag = 1 as ::core::ffi::c_int;
    'port_c_scope_34870: {
        p = 0 as ::core::ffi::c_int;
        while p <= CGlobals::NEB_Num_Images + 1 as ::core::ffi::c_int {
            'port_c_scope_34949: {
                if CGlobals::Initial_Hessian_flag == 0 as ::core::ffi::c_int {
                    'port_c_scope_35066: {
                        let mut i: ::core::ffi::c_int = 0;
                        let mut j: ::core::ffi::c_int = 0;
                        'port_c_scope_37735: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int * CGlobals::atomnum {
                                'port_c_scope_37739: {
                                    'port_c_scope_37740: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < 3 as ::core::ffi::c_int * CGlobals::atomnum {
                                            'port_c_scope_37757: {
                                                *(*invHessian.offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                    *(*invHessian.offset(i as isize)).offset(i as isize) = 1.0f64;
                                }
                                i += 1;
                            }
                        }
                    }
                } else if CGlobals::Initial_Hessian_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_35069: {
                        let mut i: ::core::ffi::c_int = 0;
                        let mut j: ::core::ffi::c_int = 0;
                        let mut k: ::core::ffi::c_int = 0;
                        let mut I: ::core::ffi::c_int = 0;
                        let mut J: ::core::ffi::c_int = 0;
                        let mut Mc_AN: ::core::ffi::c_int = 0;
                        let mut Gc_AN: ::core::ffi::c_int = 0;
                        let mut h_AN: ::core::ffi::c_int = 0;
                        let mut Gh_AN: ::core::ffi::c_int = 0;
                        let mut Rn: ::core::ffi::c_int = 0;
                        let mut wsp1: ::core::ffi::c_int = 0;
                        let mut wsp2: ::core::ffi::c_int = 0;
                        let mut m1: ::core::ffi::c_int = 0;
                        let mut m2: ::core::ffi::c_int = 0;
                        let mut n1: ::core::ffi::c_int = 0;
                        let mut n2: ::core::ffi::c_int = 0;
                        let mut r: ::core::ffi::c_double = 0.;
                        let mut g: [::core::ffi::c_double; 4] = [0.; 4];
                        let mut gr: ::core::ffi::c_double = 0.;
                        let mut d: ::core::ffi::c_double = 0.;
                        let mut Hess_tmp: *mut ::core::ffi::c_double =
                            ::core::ptr::null_mut::<::core::ffi::c_double>();
                        let mut B: [[::core::ffi::c_double; 8]; 8] = [[0.; 8]; 8];
                        B[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[0 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[0 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[0 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[0 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[0 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            -0.2573f64;
                        B[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            0.3401f64;
                        B[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            0.6937f64;
                        B[1 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            0.7126f64;
                        B[1 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            0.8335f64;
                        B[1 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            0.9491f64;
                        B[1 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            1.0000f64;
                        B[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            0.3401f64;
                        B[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            0.9652f64;
                        B[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            1.2843f64;
                        B[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            1.4625f64;
                        B[2 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            1.6549f64;
                        B[2 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            1.7190f64;
                        B[2 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            2.0000f64;
                        B[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            0.6937f64;
                        B[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            1.2843f64;
                        B[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            1.6925f64;
                        B[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            1.8238f64;
                        B[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            2.1164f64;
                        B[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            2.3185f64;
                        B[3 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            2.5000f64;
                        B[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[4 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            0.7126f64;
                        B[4 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            1.4625f64;
                        B[4 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            1.8238f64;
                        B[4 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            2.0203f64;
                        B[4 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            2.2137f64;
                        B[4 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            2.5206f64;
                        B[4 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            2.7000f64;
                        B[5 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[5 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            0.8335f64;
                        B[5 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            1.6549f64;
                        B[5 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            2.1164f64;
                        B[5 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            2.2137f64;
                        B[5 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            2.3718f64;
                        B[5 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            2.5110f64;
                        B[5 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            2.7000f64;
                        B[6 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[6 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            0.9491f64;
                        B[6 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            1.7190f64;
                        B[6 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            2.3185f64;
                        B[6 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            2.5206f64;
                        B[6 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            2.5110f64;
                        B[6 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            2.5200f64;
                        B[6 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            2.7000f64;
                        B[7 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                            0.5000f64;
                        B[7 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                            1.0000f64;
                        B[7 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                            2.0000f64;
                        B[7 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                            2.5000f64;
                        B[7 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
                            2.7000f64;
                        B[7 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
                            2.7000f64;
                        B[7 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
                            2.7000f64;
                        B[7 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
                            2.9000f64;
                        'port_c_scope_35140: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int * CGlobals::atomnum {
                                'port_c_scope_37099: {
                                    'port_c_scope_37100: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < 3 as ::core::ffi::c_int * CGlobals::atomnum {
                                            'port_c_scope_37116: {
                                                *(*Hessian.offset(i as isize)).offset(j as isize) =
                                                    0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                    *(*Hessian.offset(i as isize)).offset(i as isize) = 0.02f64;
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_35141: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::Matomnum {
                                'port_c_scope_36488: {
                                    wsp1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    m1 = *CGlobals::Spe_WhatAtom.offset(wsp1 as isize);
                                    if m1 == 1 as ::core::ffi::c_int {
                                        n1 = 1 as ::core::ffi::c_int;
                                    } else if m1 <= 10 as ::core::ffi::c_int {
                                        n1 = 2 as ::core::ffi::c_int;
                                    } else if m1 <= 18 as ::core::ffi::c_int {
                                        n1 = 3 as ::core::ffi::c_int;
                                    } else if m1 <= 36 as ::core::ffi::c_int {
                                        n1 = 4 as ::core::ffi::c_int;
                                    } else if m1 <= 54 as ::core::ffi::c_int {
                                        n1 = 5 as ::core::ffi::c_int;
                                    } else if m1 <= 86 as ::core::ffi::c_int {
                                        n1 = 6 as ::core::ffi::c_int;
                                    } else if m1 <= 103 as ::core::ffi::c_int {
                                        n1 = 7 as ::core::ffi::c_int;
                                    }
                                    if m1 == 2 as ::core::ffi::c_int
                                        || m1 == 10 as ::core::ffi::c_int
                                        || m1 == 18 as ::core::ffi::c_int
                                        || m1 == 36 as ::core::ffi::c_int
                                        || m1 == 54 as ::core::ffi::c_int
                                        || m1 == 86 as ::core::ffi::c_int
                                    {
                                        n1 = 0 as ::core::ffi::c_int;
                                    }
                                    'port_c_scope_36493: {
                                        h_AN = 1 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_36497: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wsp2 =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                m2 = *CGlobals::Spe_WhatAtom.offset(wsp2 as isize);
                                                if m2 == 1 as ::core::ffi::c_int {
                                                    n2 = 1 as ::core::ffi::c_int;
                                                } else if m2 <= 10 as ::core::ffi::c_int {
                                                    n2 = 2 as ::core::ffi::c_int;
                                                } else if m2 <= 18 as ::core::ffi::c_int {
                                                    n2 = 3 as ::core::ffi::c_int;
                                                } else if m2 <= 36 as ::core::ffi::c_int {
                                                    n2 = 4 as ::core::ffi::c_int;
                                                } else if m2 <= 54 as ::core::ffi::c_int {
                                                    n2 = 5 as ::core::ffi::c_int;
                                                } else if m2 <= 86 as ::core::ffi::c_int {
                                                    n2 = 6 as ::core::ffi::c_int;
                                                } else if m2 <= 103 as ::core::ffi::c_int {
                                                    n2 = 7 as ::core::ffi::c_int;
                                                }
                                                if m2 == 2 as ::core::ffi::c_int
                                                    || m2 == 10 as ::core::ffi::c_int
                                                    || m2 == 18 as ::core::ffi::c_int
                                                    || m2 == 36 as ::core::ffi::c_int
                                                    || m2 == 54 as ::core::ffi::c_int
                                                    || m2 == 86 as ::core::ffi::c_int
                                                {
                                                    n2 = 0 as ::core::ffi::c_int;
                                                }
                                                Rn = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                r = *(*CGlobals::Dis.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                g[1 as ::core::ffi::c_int as usize] =
                                                    (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::Gxyz
                                                            .offset(Gh_AN as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::atv.offset(Rn as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        / r;
                                                g[2 as ::core::ffi::c_int as usize] =
                                                    (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::Gxyz
                                                            .offset(Gh_AN as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::atv.offset(Rn as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                        / r;
                                                g[3 as ::core::ffi::c_int as usize] =
                                                    (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::Gxyz
                                                            .offset(Gh_AN as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::atv.offset(Rn as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                        / r;
                                                d = r - B[n1 as usize][n2 as usize];
                                                gr = 1.734f64 / d / d / d;
                                                'port_c_scope_36510: {
                                                    i = 1 as ::core::ffi::c_int;
                                                    while i <= 3 as ::core::ffi::c_int {
                                                        'port_c_scope_36594: {
                                                            'port_c_scope_36595: {
                                                                j = 1 as ::core::ffi::c_int;
                                                                while j <= 3 as ::core::ffi::c_int {
                                                                    'port_c_scope_36599: {
                                                                        *(*Hessian
                                                                            .offset(
                                                                                ((Gc_AN - 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int
                                                                                    + (i - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .offset(
                                                                                ((Gc_AN - 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int
                                                                                    + (j - 1 as ::core::ffi::c_int)) as isize,
                                                                            ) += g[i as usize] * g[j as usize] * gr;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_36511: {
                                                    i = 1 as ::core::ffi::c_int;
                                                    while i <= 3 as ::core::ffi::c_int {
                                                        'port_c_scope_36515: {
                                                            'port_c_scope_36516: {
                                                                j = 1 as ::core::ffi::c_int;
                                                                while j <= 3 as ::core::ffi::c_int {
                                                                    'port_c_scope_36520: {
                                                                        *(*Hessian
                                                                            .offset(
                                                                                ((Gc_AN - 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int
                                                                                    + (i - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .offset(
                                                                                ((Gh_AN - 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int
                                                                                    + (j - 1 as ::core::ffi::c_int)) as isize,
                                                                            ) += -g[i as usize] * g[j as usize] * gr;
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
                                Gc_AN += 1;
                            }
                        }
                        Inverse(
                            3 as ::core::ffi::c_int * CGlobals::atomnum - 1 as ::core::ffi::c_int,
                            Hessian,
                            invHessian,
                        );
                    }
                }
                'port_c_scope_34951: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= CGlobals::atomnum {
                        'port_c_scope_34955: {
                            'port_c_scope_34956: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_34960: {
                                        'port_c_scope_34961: {
                                            i2 = 1 as ::core::ffi::c_int;
                                            while i2 <= CGlobals::atomnum {
                                                'port_c_scope_34965: {
                                                    'port_c_scope_34966: {
                                                        j2 = 1 as ::core::ffi::c_int;
                                                        while j2 <= 3 as ::core::ffi::c_int {
                                                            'port_c_scope_34970: {
                                                                *(*(*(*(*(*CGlobals::InvHess.offset(p as isize)).offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(p as isize))
                                                                    .offset(i2 as isize))
                                                                    .offset(j2 as isize) = *(*invHessian
                                                                    .offset(
                                                                        ((i1 - 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int
                                                                            + (j1 - 1 as ::core::ffi::c_int)) as isize,
                                                                    ))
                                                                    .offset(
                                                                        ((i2 - 1 as ::core::ffi::c_int) * 3 as ::core::ffi::c_int
                                                                            + (j2 - 1 as ::core::ffi::c_int)) as isize,
                                                                    );
                                                            }
                                                            j2 += 1;
                                                        }
                                                    }
                                                }
                                                i2 += 1;
                                            }
                                        }
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
            }
            p += 1;
        }
    }
    'port_c_scope_34871: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int {
            'port_c_scope_34921: {
                free(*Hessian.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Hessian as *mut ::core::ffi::c_void);
    'port_c_scope_34873: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int {
            'port_c_scope_34885: {
                free(*invHessian.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(invHessian as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Inverse(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut ia: *mut *mut ::core::ffi::c_double,
) {
    let mut method_flag: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    if method_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_35165: {
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut k: ::core::ffi::c_int = 0;
            let mut w: ::core::ffi::c_double = 0.;
            let mut x: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut y: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut da: *mut *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
            x = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            y = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_35805: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                    'port_c_scope_36426: {
                        *x.offset(i as isize) = 0.0f64;
                        *y.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            da = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_35807: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                    'port_c_scope_36350: {
                        let fresh32 = &raw mut *da.offset(i as isize);
                        *fresh32 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_36352: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                                'port_c_scope_36356: {
                                    *(*da.offset(i as isize)).offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if n == -(1 as ::core::ffi::c_int) {
                'port_c_scope_35862: {
                    'port_c_scope_36299: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                            'port_c_scope_36303: {
                                'port_c_scope_36304: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::List_YOUSO
                                        [39 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_36308: {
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
                'port_c_scope_35863: {
                    'port_c_scope_35864: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= n {
                            'port_c_scope_36256: {
                                'port_c_scope_36257: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= n {
                                        'port_c_scope_36261: {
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
                    'port_c_scope_35865: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= n - 1 as ::core::ffi::c_int {
                            'port_c_scope_36127: {
                                w = 1.0f64 / *(*a.offset(k as isize)).offset(k as isize);
                                'port_c_scope_36129: {
                                    i = k + 1 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_36133: {
                                            *(*a.offset(i as isize)).offset(k as isize) =
                                                w * *(*a.offset(i as isize)).offset(k as isize);
                                            'port_c_scope_36135: {
                                                j = k + 1 as ::core::ffi::c_int;
                                                while j <= n {
                                                    'port_c_scope_36139: {
                                                        *(*a.offset(i as isize))
                                                            .offset(j as isize) = *(*a
                                                            .offset(i as isize))
                                                        .offset(j as isize)
                                                            - *(*a.offset(i as isize))
                                                                .offset(k as isize)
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
                    'port_c_scope_35866: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= n {
                            'port_c_scope_35918: {
                                'port_c_scope_35919: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_36039: {
                                            if i == k {
                                                *y.offset(i as isize) = 1.0f64;
                                            } else {
                                                *y.offset(i as isize) = 0.0f64;
                                            }
                                            'port_c_scope_36041: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j <= i - 1 as ::core::ffi::c_int {
                                                    'port_c_scope_36045: {
                                                        *y.offset(i as isize) = *y
                                                            .offset(i as isize)
                                                            - *(*a.offset(i as isize))
                                                                .offset(j as isize)
                                                                * *y.offset(j as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                'port_c_scope_35920: {
                                    i = n;
                                    while 0 as ::core::ffi::c_int <= i {
                                        'port_c_scope_35924: {
                                            *x.offset(i as isize) = *y.offset(i as isize);
                                            'port_c_scope_35926: {
                                                j = n;
                                                while i + 1 as ::core::ffi::c_int <= j {
                                                    'port_c_scope_35972: {
                                                        *x.offset(i as isize) = *x
                                                            .offset(i as isize)
                                                            - *(*a.offset(i as isize))
                                                                .offset(j as isize)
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
                    'port_c_scope_35867: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= n {
                            'port_c_scope_35871: {
                                'port_c_scope_35872: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= n {
                                        'port_c_scope_35876: {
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
            'port_c_scope_35811: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                    'port_c_scope_35823: {
                        free(*da.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(da as *mut ::core::ffi::c_void);
        }
    } else if method_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_35168: {
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut M: ::core::ffi::c_int = 0;
            let mut N: ::core::ffi::c_int = 0;
            let mut LDA: ::core::ffi::c_int = 0;
            let mut INFO: ::core::ffi::c_int = 0;
            let mut IPIV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
            let mut LWORK: ::core::ffi::c_int = 0;
            let mut A: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut WORK: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            A = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            WORK = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            IPIV = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_35554: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_35699: {
                        'port_c_scope_35700: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_35704: {
                                    *A.offset((i * (n + 1 as ::core::ffi::c_int) + j) as isize) =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            M = n + 1 as ::core::ffi::c_int;
            N = M;
            LDA = M;
            LWORK = M;
            dgetrf_(
                &raw mut M,
                &raw mut N,
                A,
                &raw mut LDA,
                IPIV as *mut INTEGER,
                &raw mut INFO,
            );
            dgetri_(
                &raw mut N,
                A,
                &raw mut LDA,
                IPIV as *mut INTEGER,
                WORK,
                &raw mut LWORK,
                &raw mut INFO,
            );
            'port_c_scope_35561: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_35589: {
                        'port_c_scope_35590: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_35594: {
                                    *(*ia.offset(i as isize)).offset(j as isize) =
                                        *A.offset((i * (n + 1 as ::core::ffi::c_int) + j) as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            free(A as *mut ::core::ffi::c_void);
            free(WORK as *mut ::core::ffi::c_void);
            free(IPIV as *mut ::core::ffi::c_void);
        }
    } else if method_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_35171: {
            let mut N: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut k: ::core::ffi::c_int = 0;
            let mut A: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut B: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut ko: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut sum: ::core::ffi::c_double = 0.;
            N = n + 1 as ::core::ffi::c_int;
            A = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            B = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            ko = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_35179: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_35436: {
                        'port_c_scope_35437: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_35441: {
                                    *A.offset((j * N + i) as isize) =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            Eigen_lapack3(A, ko, N, N);
            'port_c_scope_35181: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_35394: {
                        *ko.offset(i as isize) = 1.0f64 / (*ko.offset(i as isize) + 1.0e-13f64);
                    }
                    i += 1;
                }
            }
            'port_c_scope_35182: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_35337: {
                        'port_c_scope_35338: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_35342: {
                                    *B.offset((i * N + j) as isize) =
                                        *A.offset((i * N + j) as isize) * *ko.offset(i as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_35183: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_35300: {
                        'port_c_scope_35301: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_35305: {
                                    *(*ia.offset(i as isize)).offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_35184: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_35212: {
                        'port_c_scope_35213: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_35217: {
                                    sum = 0.0f64;
                                    'port_c_scope_35219: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < N {
                                            'port_c_scope_35239: {
                                                sum += *A.offset((k * N + i) as isize)
                                                    * *B.offset((k * N + j) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                    *(*ia.offset(i as isize)).offset(j as isize) = sum;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            free(A as *mut ::core::ffi::c_void);
            free(B as *mut ::core::ffi::c_void);
            free(ko as *mut ::core::ffi::c_void);
        }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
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
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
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
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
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
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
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
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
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
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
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
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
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
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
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
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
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
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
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
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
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
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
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
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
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
        pub(super) static mut level_fileout: ::core::ffi::c_int;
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
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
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
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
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
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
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
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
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
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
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
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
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
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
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
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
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
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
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
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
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
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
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
        pub(super) static mut np_rows2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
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
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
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
    pub static mut All_Grid_Origin: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Tmp_Grid_Origin: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut tmp_neb_atom_coordinates: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut His_neb_atom_coordinates: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut InvHess: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Vec0: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut atomFixedXYZ: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut fileXYZ: [::core::ffi::c_char; 500] = unsafe {
        ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".neb.xyz\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    )
    };
    pub(super) static mut fileMD: [::core::ffi::c_char; 500] = unsafe {
        ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".neb.md\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    )
    };
    #[no_mangle]
    pub static mut system_name: [::core::ffi::c_char; 500] = [0; 500];
    #[no_mangle]
    pub static mut WhatSpecies_NEB: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Spe_WhatAtom_NEB: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut SpeName_NEB: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    #[no_mangle]
    pub static mut PN: ::core::ffi::c_int = 0;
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
pub struct ompi_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_op_t {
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
