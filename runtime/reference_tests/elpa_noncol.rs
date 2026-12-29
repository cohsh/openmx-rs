// Original source: source/elpa_noncol.c.
// /*************************************************************************
//   elpa_noncol.c:
//
//   elpa_noncol.c is a program to read a file of *.scfout, and to diagonalize
//   the generalized eigenvalue problem within a non-collinear DFT calculation.
//
//   Usage: ./mpirun -np 10 ./elpa_noncol filename.scfout
//
//   Log of elpa_noncol.c:
//
//      05/Dec./2023  Released by T. Ozaki
//
// **************************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn atof(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

    fn MPI_Abort(comm: MPI_Comm, errorcode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_c2f(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_split(
        comm: MPI_Comm,
        color: ::core::ffi::c_int,
        key: ::core::ffi::c_int,
        newcomm: *mut MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Init"]
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn Cblacs_barrier(_: ::core::ffi::c_int, _: *mut ::core::ffi::c_char);
    fn pzgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        alpha: *mut dcomplex,
        s: *mut dcomplex,
        ONE1: *mut ::core::ffi::c_int,
        ONE2: *mut ::core::ffi::c_int,
        descH: *mut ::core::ffi::c_int,
        Ss: *mut dcomplex,
        ONE3: *mut ::core::ffi::c_int,
        ONE4: *mut ::core::ffi::c_int,
        descS: *mut ::core::ffi::c_int,
        beta: *mut dcomplex,
        Cs: *mut dcomplex,
        ONE5: *mut ::core::ffi::c_int,
        ONE6: *mut ::core::ffi::c_int,
        descC: *mut ::core::ffi::c_int,
    );
    fn solve_evp_complex_(
        n1: *mut ::core::ffi::c_int,
        n2: *mut ::core::ffi::c_int,
        Cs: *mut dcomplex,
        na_rows1: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        Ss: *mut dcomplex,
        na_rows2: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
    );
    fn elpa_solve_evp_complex_2stage_double_impl_(
        n: *mut ::core::ffi::c_int,
        MaxN: *mut ::core::ffi::c_int,
        Hs: *mut dcomplex,
        na_rows1: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        Cs: *mut dcomplex,
        na_rows2: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        na_cols1: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
        mpiworld: *mut ::core::ffi::c_int,
    );
    fn numroc_(
        n: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        iproc: *mut ::core::ffi::c_int,
        isrcproc: *mut ::core::ffi::c_int,
        nprocs: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Csys2blacs_handle(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn descinit_(
        desc: *mut ::core::ffi::c_int,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        mb: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        irsrc: *mut ::core::ffi::c_int,
        icsrc: *mut ::core::ffi::c_int,
        ictxt: *mut ::core::ffi::c_int,
        lld: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn Cblacs_gridinit(
        context: *mut ::core::ffi::c_int,
        order: *mut ::core::ffi::c_char,
        np_row: ::core::ffi::c_int,
        np_col: ::core::ffi::c_int,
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
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const fp_bsize: ::core::ffi::c_int = 1048576 as ::core::ffi::c_int;
pub const SCFOUT_VERSION: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LATEST_VERSION: ::core::ffi::c_int = 3 as ::core::ffi::c_int;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    let mut scf_eigen_lib_flag: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    MPI_Init(&raw mut argc, &raw mut argv);
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut numprocs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myid);
    k1 = atof(*argv.offset(2 as ::core::ffi::c_int as isize));
    k2 = atof(*argv.offset(3 as ::core::ffi::c_int as isize));
    k3 = atof(*argv.offset(4 as ::core::ffi::c_int as isize));
    set_Ss2_Hs2(
        Port_set_literal.as_ptr() as *mut ::core::ffi::c_char,
        argv,
        k1,
        k2,
        k3,
    );
    MPI_Comm_split(
        MPI_COMM_WORLD,
        CGlobals::my_pcol2,
        CGlobals::my_prow2,
        &raw mut mpi_comm_rows,
    );
    MPI_Comm_split(
        MPI_COMM_WORLD,
        CGlobals::my_prow2,
        CGlobals::my_pcol2,
        &raw mut mpi_comm_cols,
    );
    mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
    mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
    if scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_15099: {
            solve_evp_complex_(
                &raw mut CGlobals::MatDim2,
                &raw mut CGlobals::MatDim2,
                CGlobals::Ss2,
                &raw mut CGlobals::na_rows2,
                CGlobals::eval,
                CGlobals::Cs2,
                &raw mut CGlobals::na_rows2,
                &raw mut CGlobals::nblk2,
                &raw mut mpi_comm_rows_int,
                &raw mut mpi_comm_cols_int,
            );
        }
    } else if scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_15102: {
            let mut mpiworld: ::core::ffi::c_int = 0;
            mpiworld = MPI_Comm_c2f(MPI_COMM_WORLD);
            elpa_solve_evp_complex_2stage_double_impl_(
                &raw mut CGlobals::MatDim2,
                &raw mut CGlobals::MatDim2,
                CGlobals::Ss2,
                &raw mut CGlobals::na_rows2,
                CGlobals::eval,
                CGlobals::Cs2,
                &raw mut CGlobals::na_rows2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::na_cols2,
                &raw mut mpi_comm_rows_int,
                &raw mut mpi_comm_cols_int,
                &raw mut mpiworld,
            );
        }
    }
    'port_c_scope_14580: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim2 {
            'port_c_scope_15071: {
                *CGlobals::eval.offset(i as isize) =
                    1.0f64 / sqrt(*CGlobals::eval.offset(i as isize));
            }
            i += 1;
        }
    }
    'port_c_scope_14581: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows2 {
            'port_c_scope_14939: {
                'port_c_scope_14940: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::na_cols2 {
                        'port_c_scope_14944: {
                            jg = CGlobals::np_cols2 * CGlobals::nblk2 * (j / CGlobals::nblk2)
                                + j % CGlobals::nblk2
                                + (CGlobals::np_cols2 + CGlobals::my_pcol2) % CGlobals::np_cols2
                                    * CGlobals::nblk2;
                            (*CGlobals::Ss2.offset((j * CGlobals::na_rows2 + i) as isize)).r =
                                (*CGlobals::Cs2.offset((j * CGlobals::na_rows2 + i) as isize)).r
                                    * *CGlobals::eval.offset(jg as isize);
                            (*CGlobals::Ss2.offset((j * CGlobals::na_rows2 + i) as isize)).i =
                                (*CGlobals::Cs2.offset((j * CGlobals::na_rows2 + i) as isize)).i
                                    * *CGlobals::eval.offset(jg as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_14582: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows_max2 * CGlobals::na_cols_max2 {
            'port_c_scope_14906: {
                (*CGlobals::Cs2.offset(i as isize)).r = 0.0f64;
                (*CGlobals::Cs2.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    Cblacs_barrier(
        CGlobals::ictxt1_2,
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pzgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut CGlobals::MatDim2,
        &raw mut CGlobals::MatDim2,
        &raw mut CGlobals::MatDim2,
        &raw mut alpha,
        CGlobals::Hs2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH2 as *mut ::core::ffi::c_int,
        CGlobals::Ss2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS2 as *mut ::core::ffi::c_int,
        &raw mut beta,
        CGlobals::Cs2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC2 as *mut ::core::ffi::c_int,
    );
    'port_c_scope_14585: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows2 * CGlobals::na_cols2 {
            'port_c_scope_14822: {
                (*CGlobals::Hs2.offset(i as isize)).r = 0.0f64;
                (*CGlobals::Hs2.offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    Cblacs_barrier(
        CGlobals::ictxt1_2,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pzgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut CGlobals::MatDim2,
        &raw mut CGlobals::MatDim2,
        &raw mut CGlobals::MatDim2,
        &raw mut alpha,
        CGlobals::Ss2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS2 as *mut ::core::ffi::c_int,
        CGlobals::Cs2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC2 as *mut ::core::ffi::c_int,
        &raw mut beta,
        CGlobals::Hs2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH2 as *mut ::core::ffi::c_int,
    );
    if scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_14671: {
            solve_evp_complex_(
                &raw mut CGlobals::MatDim2,
                &raw mut CGlobals::MatDim2,
                CGlobals::Hs2,
                &raw mut CGlobals::na_rows2,
                CGlobals::eval,
                CGlobals::Cs2,
                &raw mut CGlobals::na_rows2,
                &raw mut CGlobals::nblk2,
                &raw mut mpi_comm_rows_int,
                &raw mut mpi_comm_cols_int,
            );
        }
    } else if scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_14674: {
            let mut mpiworld: ::core::ffi::c_int = 0;
            mpiworld = MPI_Comm_c2f(MPI_COMM_WORLD);
            elpa_solve_evp_complex_2stage_double_impl_(
                &raw mut CGlobals::MatDim2,
                &raw mut CGlobals::MatDim2,
                CGlobals::Hs2,
                &raw mut CGlobals::na_rows2,
                CGlobals::eval,
                CGlobals::Cs2,
                &raw mut CGlobals::na_rows2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::na_cols2,
                &raw mut mpi_comm_rows_int,
                &raw mut mpi_comm_cols_int,
                &raw mut mpiworld,
            );
        }
    }
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_14634: {
            'port_c_scope_14635: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::MatDim2 {
                    'port_c_scope_14639: {
                        printf(
                            b"i=%2d eigenvalues=%15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *CGlobals::eval.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    MPI_Comm_free(&raw mut mpi_comm_rows);
    MPI_Comm_free(&raw mut mpi_comm_cols);
    set_Ss2_Hs2(
        Port_free_literal.as_ptr() as *mut ::core::ffi::c_char,
        argv,
        k1,
        k2,
        k3,
    );
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn set_Ss2_Hs2(
    mut mode: *mut ::core::ffi::c_char,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    static mut first_flag: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut version: ::core::ffi::c_int = 0;
    let mut order_max: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut il: ::core::ffi::c_int = 0;
    let mut jl: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut brow: ::core::ffi::c_int = 0;
    let mut bcol: ::core::ffi::c_int = 0;
    let mut prow: ::core::ffi::c_int = 0;
    let mut pcol: ::core::ffi::c_int = 0;
    let mut brow2: ::core::ffi::c_int = 0;
    let mut bcol2: ::core::ffi::c_int = 0;
    let mut prow2: ::core::ffi::c_int = 0;
    let mut pcol2: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut p_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut d_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut numprocs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myid);
    if mode == Port_set_literal.as_ptr() as *mut ::core::ffi::c_char {
        'port_c_scope_8625: {
            fp = fopen(
                *argv.offset(1 as ::core::ffi::c_int as isize),
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_8819: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    if myid == 0 as ::core::ffi::c_int {
                        'port_c_scope_14434: {
                            printf(
                                b"\nRead the scfout file (%s)\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                *argv.offset(1 as ::core::ffi::c_int as isize),
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                    fread(
                        &raw mut i_vec as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        6 as size_t,
                        fp,
                    );
                    let mut conversionSwitch: ::core::ffi::c_int = 0;
                    if i_vec[1 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
                        && i_vec[1 as ::core::ffi::c_int as usize] < 0 as ::core::ffi::c_int
                        || i_vec[1 as ::core::ffi::c_int as usize]
                            > LATEST_VERSION as ::core::ffi::c_int * 4 as ::core::ffi::c_int
                                + 3 as ::core::ffi::c_int
                    {
                        'port_c_scope_14257: {
                            conversionSwitch = 1 as ::core::ffi::c_int;
                            let mut i: ::core::ffi::c_int = 0;
                            'port_c_scope_14265: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 6 as ::core::ffi::c_int {
                                    'port_c_scope_14325: {
                                        let mut value: ::core::ffi::c_int = *(&raw mut i_vec
                                            as *mut ::core::ffi::c_int)
                                            .offset(i as isize);
                                        let mut r#in: *mut ::core::ffi::c_char =
                                            &raw mut value as *mut ::core::ffi::c_char;
                                        let mut out: *mut ::core::ffi::c_char = (&raw mut i_vec
                                            as *mut ::core::ffi::c_int)
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_char;
                                        let mut j: ::core::ffi::c_int = 0;
                                        'port_c_scope_14330: {
                                            j = 0 as ::core::ffi::c_int;
                                            while (j as usize)
                                                < ::core::mem::size_of::<::core::ffi::c_int>()
                                                    as usize
                                            {
                                                'port_c_scope_14334: {
                                                    *out.offset(j as isize) = *r#in.offset(
                                                        (::core::mem::size_of::<::core::ffi::c_int>(
                                                        )
                                                            as usize)
                                                            .wrapping_sub(j as usize)
                                                            .wrapping_sub(1 as usize)
                                                            as isize,
                                                    );
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            if i_vec[1 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
                                && i_vec[1 as ::core::ffi::c_int as usize] < 0 as ::core::ffi::c_int
                                || i_vec[1 as ::core::ffi::c_int as usize]
                                    > LATEST_VERSION as ::core::ffi::c_int * 4 as ::core::ffi::c_int
                                        + 3 as ::core::ffi::c_int
                            {
                                'port_c_scope_14268: {
                                    puts(
                                        b"Error: Mismatch of the endianness\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    fflush(CGlobals::stdout);
                                    MPI_Abort(MPI_COMM_WORLD, 1 as ::core::ffi::c_int);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_14258: {
                            conversionSwitch = 0 as ::core::ffi::c_int;
                        }
                    }
                    CGlobals::atomnum = i_vec[0 as ::core::ffi::c_int as usize];
                    CGlobals::SpinP_switch =
                        i_vec[1 as ::core::ffi::c_int as usize] % 4 as ::core::ffi::c_int;
                    version = i_vec[1 as ::core::ffi::c_int as usize] / 4 as ::core::ffi::c_int;
                    let mut openmxVersion: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_14200: {
                            if myid == 0 as ::core::ffi::c_int {
                                'port_c_scope_14212: {
                                    printf(
                                        b"The code is valid for the non-collinear case.\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                    if version == 0 as ::core::ffi::c_int {
                        'port_c_scope_14150: {
                            openmxVersion = b"3.7, 3.8 or an older distribution\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    } else if version == 1 as ::core::ffi::c_int {
                        'port_c_scope_14153: {
                            openmxVersion = b"3.7.x (for development of HWC)\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    } else if version == 2 as ::core::ffi::c_int {
                        'port_c_scope_14156: {
                            openmxVersion = b"3.7.x (for development of HWF)\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    } else if version == 3 as ::core::ffi::c_int {
                        'port_c_scope_14159: {
                            openmxVersion = b"3.9\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    }
                    if version != SCFOUT_VERSION {
                        'port_c_scope_14110: {
                            if myid == 0 as ::core::ffi::c_int {
                                'port_c_scope_14124: {
                                    printf(
                                        b"The file format of the SCFOUT file:  %d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        version,
                                    );
                                    printf(
                                        b"The vesion is not supported by the current read_scfout\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                    if myid == 0 as ::core::ffi::c_int {
                        'port_c_scope_14105: {}
                    }
                    CGlobals::Catomnum = i_vec[2 as ::core::ffi::c_int as usize];
                    CGlobals::Latomnum = i_vec[3 as ::core::ffi::c_int as usize];
                    CGlobals::Ratomnum = i_vec[4 as ::core::ffi::c_int as usize];
                    CGlobals::TCpyCell = i_vec[5 as ::core::ffi::c_int as usize];
                    'port_c_scope_13975: {
                        fread(
                            &raw mut i_vec as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_13980: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_13982: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 1 as ::core::ffi::c_int {
                                        'port_c_scope_13986: {
                                            let mut out: *mut ::core::ffi::c_char = (&raw mut i_vec
                                                as *mut ::core::ffi::c_int)
                                                .offset(dATA as isize)
                                                as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_13989: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while (bYTE as usize)
                                                    < (::core::mem::size_of::<::core::ffi::c_int>()
                                                        as usize)
                                                        .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_13993: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_int,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_int,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    order_max = i_vec[0 as ::core::ffi::c_int as usize];
                    if first_flag != 0 {
                        'port_c_scope_13920: {
                            CGlobals::atv = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_13922: {
                                Rn = 0 as ::core::ffi::c_int;
                                while Rn <= CGlobals::TCpyCell {
                                    'port_c_scope_13926: {
                                        let fresh0 = &raw mut *CGlobals::atv.offset(Rn as isize);
                                        *fresh0 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(4 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    Rn += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_8878: {
                        Rn = 0 as ::core::ffi::c_int;
                        while Rn <= CGlobals::TCpyCell {
                            'port_c_scope_13800: {
                                'port_c_scope_13802: {
                                    fread(
                                        *CGlobals::atv.offset(Rn as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        4 as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_13807: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_13809: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_13813: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::atv.offset(Rn as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_13816: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_13820: {
                                                                    let mut tmp: ::core::ffi::c_char = *out
                                                                        .offset(bYTE as isize);
                                                                    *out.offset(bYTE as isize) = *out
                                                                        .offset(
                                                                            (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                .wrapping_sub(bYTE as usize)
                                                                                .wrapping_sub(1 as usize) as isize,
                                                                        );
                                                                    *out.offset(
                                                                        (::core::mem::size_of::<
                                                                            ::core::ffi::c_double,
                                                                        >(
                                                                        )
                                                                            as usize)
                                                                            .wrapping_sub(
                                                                                bYTE as usize,
                                                                            )
                                                                            .wrapping_sub(
                                                                                1 as usize,
                                                                            )
                                                                            as isize,
                                                                    ) = tmp;
                                                                }
                                                                bYTE += 1;
                                                            }
                                                        }
                                                    }
                                                    dATA += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Rn += 1;
                        }
                    }
                    if first_flag != 0 {
                        'port_c_scope_13752: {
                            CGlobals::atv_ijk = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            'port_c_scope_13754: {
                                Rn = 0 as ::core::ffi::c_int;
                                while Rn <= CGlobals::TCpyCell {
                                    'port_c_scope_13758: {
                                        let fresh1 =
                                            &raw mut *CGlobals::atv_ijk.offset(Rn as isize);
                                        *fresh1 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(4 as size_t),
                                        )
                                            as *mut ::core::ffi::c_int;
                                    }
                                    Rn += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_8880: {
                        Rn = 0 as ::core::ffi::c_int;
                        while Rn <= CGlobals::TCpyCell {
                            'port_c_scope_13632: {
                                'port_c_scope_13634: {
                                    fread(
                                        *CGlobals::atv_ijk.offset(Rn as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        4 as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_13639: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_13641: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_13645: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::atv_ijk.offset(Rn as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_13648: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_13652: {
                                                                    let mut tmp: ::core::ffi::c_char = *out
                                                                        .offset(bYTE as isize);
                                                                    *out.offset(bYTE as isize) =
                                                                        *out.offset(
                                                                            (::core::mem::size_of::<
                                                                                ::core::ffi::c_int,
                                                                            >(
                                                                            )
                                                                                as usize)
                                                                                .wrapping_sub(
                                                                                    bYTE as usize,
                                                                                )
                                                                                .wrapping_sub(
                                                                                    1 as usize,
                                                                                )
                                                                                as isize,
                                                                        );
                                                                    *out.offset(
                                                                        (::core::mem::size_of::<
                                                                            ::core::ffi::c_int,
                                                                        >(
                                                                        )
                                                                            as usize)
                                                                            .wrapping_sub(
                                                                                bYTE as usize,
                                                                            )
                                                                            .wrapping_sub(
                                                                                1 as usize,
                                                                            )
                                                                            as isize,
                                                                    ) = tmp;
                                                                }
                                                                bYTE += 1;
                                                            }
                                                        }
                                                    }
                                                    dATA += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Rn += 1;
                        }
                    }
                    if first_flag != 0 {
                        'port_c_scope_13597: {
                            CGlobals::Total_NumOrbs = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut ::core::ffi::c_int;
                            CGlobals::FNAN = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut ::core::ffi::c_int;
                        }
                    }
                    p_vec = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::atomnum as size_t),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_13482: {
                        fread(
                            p_vec as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            CGlobals::atomnum as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_13487: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_13489: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < CGlobals::atomnum {
                                        'port_c_scope_13493: {
                                            let mut out: *mut ::core::ffi::c_char = p_vec
                                                .offset(dATA as isize)
                                                as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_13496: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while (bYTE as usize)
                                                    < (::core::mem::size_of::<::core::ffi::c_int>()
                                                        as usize)
                                                        .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_13500: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_int,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_int,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    *CGlobals::Total_NumOrbs.offset(0 as ::core::ffi::c_int as isize) =
                        1 as ::core::ffi::c_int;
                    'port_c_scope_8885: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_13452: {
                                *CGlobals::Total_NumOrbs.offset(ct_AN as isize) =
                                    *p_vec.offset((ct_AN - 1 as ::core::ffi::c_int) as isize);
                            }
                            ct_AN += 1;
                        }
                    }
                    free(p_vec as *mut ::core::ffi::c_void);
                    p_vec = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::atomnum as size_t),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_13329: {
                        fread(
                            p_vec as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            CGlobals::atomnum as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_13334: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_13336: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < CGlobals::atomnum {
                                        'port_c_scope_13340: {
                                            let mut out: *mut ::core::ffi::c_char = p_vec
                                                .offset(dATA as isize)
                                                as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_13343: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while (bYTE as usize)
                                                    < (::core::mem::size_of::<::core::ffi::c_int>()
                                                        as usize)
                                                        .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_13347: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_int,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_int,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                        0 as ::core::ffi::c_int;
                    'port_c_scope_8890: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_13299: {
                                *CGlobals::FNAN.offset(ct_AN as isize) =
                                    *p_vec.offset((ct_AN - 1 as ::core::ffi::c_int) as isize);
                            }
                            ct_AN += 1;
                        }
                    }
                    free(p_vec as *mut ::core::ffi::c_void);
                    if first_flag != 0 {
                        'port_c_scope_13185: {
                            CGlobals::natn = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            'port_c_scope_13187: {
                                ct_AN = 0 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_13242: {
                                        let fresh2 =
                                            &raw mut *CGlobals::natn.offset(ct_AN as isize);
                                        *fresh2 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*CGlobals::FNAN.offset(ct_AN as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_int;
                                    }
                                    ct_AN += 1;
                                }
                            }
                            CGlobals::ncn = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            'port_c_scope_13189: {
                                ct_AN = 0 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_13193: {
                                        let fresh3 = &raw mut *CGlobals::ncn.offset(ct_AN as isize);
                                        *fresh3 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*CGlobals::FNAN.offset(ct_AN as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_int;
                                    }
                                    ct_AN += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_8893: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_13051: {
                                'port_c_scope_13053: {
                                    fread(
                                        *CGlobals::natn.offset(ct_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        (*CGlobals::FNAN.offset(ct_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_13058: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_13060: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA
                                                    < *CGlobals::FNAN.offset(ct_AN as isize)
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13064: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::natn.offset(ct_AN as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_13067: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_13071: {
                                                                    let mut tmp: ::core::ffi::c_char = *out
                                                                        .offset(bYTE as isize);
                                                                    *out.offset(bYTE as isize) =
                                                                        *out.offset(
                                                                            (::core::mem::size_of::<
                                                                                ::core::ffi::c_int,
                                                                            >(
                                                                            )
                                                                                as usize)
                                                                                .wrapping_sub(
                                                                                    bYTE as usize,
                                                                                )
                                                                                .wrapping_sub(
                                                                                    1 as usize,
                                                                                )
                                                                                as isize,
                                                                        );
                                                                    *out.offset(
                                                                        (::core::mem::size_of::<
                                                                            ::core::ffi::c_int,
                                                                        >(
                                                                        )
                                                                            as usize)
                                                                            .wrapping_sub(
                                                                                bYTE as usize,
                                                                            )
                                                                            .wrapping_sub(
                                                                                1 as usize,
                                                                            )
                                                                            as isize,
                                                                    ) = tmp;
                                                                }
                                                                bYTE += 1;
                                                            }
                                                        }
                                                    }
                                                    dATA += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            ct_AN += 1;
                        }
                    }
                    'port_c_scope_8894: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_12915: {
                                'port_c_scope_12917: {
                                    fread(
                                        *CGlobals::ncn.offset(ct_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        (*CGlobals::FNAN.offset(ct_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_12922: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_12924: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA
                                                    < *CGlobals::FNAN.offset(ct_AN as isize)
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_12928: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::ncn.offset(ct_AN as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_12931: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_12935: {
                                                                    let mut tmp: ::core::ffi::c_char = *out
                                                                        .offset(bYTE as isize);
                                                                    *out.offset(bYTE as isize) =
                                                                        *out.offset(
                                                                            (::core::mem::size_of::<
                                                                                ::core::ffi::c_int,
                                                                            >(
                                                                            )
                                                                                as usize)
                                                                                .wrapping_sub(
                                                                                    bYTE as usize,
                                                                                )
                                                                                .wrapping_sub(
                                                                                    1 as usize,
                                                                                )
                                                                                as isize,
                                                                        );
                                                                    *out.offset(
                                                                        (::core::mem::size_of::<
                                                                            ::core::ffi::c_int,
                                                                        >(
                                                                        )
                                                                            as usize)
                                                                            .wrapping_sub(
                                                                                bYTE as usize,
                                                                            )
                                                                            .wrapping_sub(
                                                                                1 as usize,
                                                                            )
                                                                            as isize,
                                                                    ) = tmp;
                                                                }
                                                                bYTE += 1;
                                                            }
                                                        }
                                                    }
                                                    dATA += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            ct_AN += 1;
                        }
                    }
                    'port_c_scope_12805: {
                        fread(
                            &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12810: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12812: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_12816: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::tv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12819: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while
                                                    (bYTE as usize)
                                                        < (::core::mem::size_of::<
                                                            ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as usize)
                                                            .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12823: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    'port_c_scope_12698: {
                        fread(
                            &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12703: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12705: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_12709: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::tv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12712: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while
                                                    (bYTE as usize)
                                                        < (::core::mem::size_of::<
                                                            ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as usize)
                                                            .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12716: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    'port_c_scope_12591: {
                        fread(
                            &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12596: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12598: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_12602: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::tv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12605: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while
                                                    (bYTE as usize)
                                                        < (::core::mem::size_of::<
                                                            ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as usize)
                                                            .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12609: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    'port_c_scope_12484: {
                        fread(
                            &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12489: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12491: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_12495: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::rtv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12498: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while
                                                    (bYTE as usize)
                                                        < (::core::mem::size_of::<
                                                            ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as usize)
                                                            .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12502: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    'port_c_scope_12377: {
                        fread(
                            &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12382: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12384: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_12388: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::rtv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12391: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while
                                                    (bYTE as usize)
                                                        < (::core::mem::size_of::<
                                                            ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as usize)
                                                            .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12395: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    'port_c_scope_12269: {
                        fread(
                            &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12274: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12276: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_12280: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::rtv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12283: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while
                                                    (bYTE as usize)
                                                        < (::core::mem::size_of::<
                                                            ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as usize)
                                                            .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12287: {
                                                        let mut tmp: ::core::ffi::c_char =
                                                            *out.offset(bYTE as isize);
                                                        *out.offset(bYTE as isize) = *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        );
                                                        *out.offset(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as usize)
                                                                .wrapping_sub(bYTE as usize)
                                                                .wrapping_sub(1 as usize)
                                                                as isize,
                                                        ) = tmp;
                                                    }
                                                    bYTE += 1;
                                                }
                                            }
                                        }
                                        dATA += 1;
                                    }
                                }
                            }
                        }
                    }
                    'port_c_scope_8901: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_12156: {
                                'port_c_scope_12158: {
                                    fread(
                                        &raw mut d_vec as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        4 as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_12163: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_12165: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_12169: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (&raw mut d_vec
                                                                as *mut ::core::ffi::c_double)
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_12172: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_12176: {
                                                                    let mut tmp: ::core::ffi::c_char = *out
                                                                        .offset(bYTE as isize);
                                                                    *out.offset(bYTE as isize) = *out
                                                                        .offset(
                                                                            (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                .wrapping_sub(bYTE as usize)
                                                                                .wrapping_sub(1 as usize) as isize,
                                                                        );
                                                                    *out.offset(
                                                                        (::core::mem::size_of::<
                                                                            ::core::ffi::c_double,
                                                                        >(
                                                                        )
                                                                            as usize)
                                                                            .wrapping_sub(
                                                                                bYTE as usize,
                                                                            )
                                                                            .wrapping_sub(
                                                                                1 as usize,
                                                                            )
                                                                            as isize,
                                                                    ) = tmp;
                                                                }
                                                                bYTE += 1;
                                                            }
                                                        }
                                                    }
                                                    dATA += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            ct_AN += 1;
                        }
                    }
                    let mut nblk_m: ::core::ffi::c_int = 0;
                    let mut info: ::core::ffi::c_int = 0;
                    let mut maxTNO: ::core::ffi::c_int = 0;
                    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                    if first_flag != 0 {
                        'port_c_scope_12135: {
                            CGlobals::MP = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                    }
                    CGlobals::MatDim = 0 as ::core::ffi::c_int;
                    maxTNO = 0 as ::core::ffi::c_int;
                    'port_c_scope_8906: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_12080: {
                                *CGlobals::MP.offset(ct_AN as isize) =
                                    CGlobals::MatDim + 1 as ::core::ffi::c_int;
                                CGlobals::MatDim += *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                if maxTNO < *CGlobals::Total_NumOrbs.offset(ct_AN as isize) {
                                    maxTNO = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                }
                            }
                            ct_AN += 1;
                        }
                    }
                    CGlobals::MatDim2 = 2 as ::core::ffi::c_int * CGlobals::MatDim;
                    if first_flag != 0 {
                        'port_c_scope_12054: {
                            CGlobals::eval = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::MatDim2 + 3 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut ::core::ffi::c_double;
                        }
                    }
                    let mut nblk_m2: ::core::ffi::c_int = 0;
                    CGlobals::np_cols2 =
                        sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    while !(numprocs % CGlobals::np_cols2 == 0 as ::core::ffi::c_int) {
                        CGlobals::np_cols2 -= 1;
                        if !(CGlobals::np_cols2 >= 2 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    CGlobals::np_rows2 = numprocs / CGlobals::np_cols2;
                    nblk_m2 = CGlobals::NBLK;
                    while (nblk_m2 * CGlobals::np_rows2 > CGlobals::MatDim2
                        || nblk_m2 * CGlobals::np_cols2 > CGlobals::MatDim2)
                        && nblk_m2 > 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_11984: {
                            nblk_m2 /= 2 as ::core::ffi::c_int;
                        }
                    }
                    if nblk_m2 < 1 as ::core::ffi::c_int {
                        nblk_m2 = 1 as ::core::ffi::c_int;
                    }
                    MPI_Allreduce(
                        &raw mut nblk_m2 as *const ::core::ffi::c_void,
                        &raw mut CGlobals::nblk2 as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        MPI_MIN,
                        MPI_COMM_WORLD,
                    );
                    CGlobals::my_prow2 = myid / CGlobals::np_cols2;
                    CGlobals::my_pcol2 = myid % CGlobals::np_cols2;
                    CGlobals::na_rows2 = numroc_(
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::nblk2,
                        &raw mut CGlobals::my_prow2,
                        &raw mut ZERO,
                        &raw mut CGlobals::np_rows2,
                    );
                    CGlobals::na_cols2 = numroc_(
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::nblk2,
                        &raw mut CGlobals::my_pcol2,
                        &raw mut ZERO,
                        &raw mut CGlobals::np_cols2,
                    );
                    CGlobals::bhandle1_2 = Csys2blacs_handle(MPI_COMM_WORLD);
                    CGlobals::ictxt1_2 = CGlobals::bhandle1_2;
                    Cblacs_gridinit(
                        &raw mut CGlobals::ictxt1_2,
                        b"Row\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        CGlobals::np_rows2,
                        CGlobals::np_cols2,
                    );
                    if first_flag != 0 {
                        'port_c_scope_11815: {
                            CGlobals::Ss2 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                                    .wrapping_mul(CGlobals::na_cols2 as size_t),
                            ) as *mut dcomplex;
                            CGlobals::Hs2 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                                    .wrapping_mul(CGlobals::na_cols2 as size_t),
                            ) as *mut dcomplex;
                            CGlobals::Cs2 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                                    .wrapping_mul(CGlobals::na_cols2 as size_t),
                            ) as *mut dcomplex;
                        }
                    }
                    'port_c_scope_8925: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows2 * CGlobals::na_cols2 {
                            'port_c_scope_11748: {
                                (*CGlobals::Ss2.offset(i as isize)).r = 0.0f64;
                                (*CGlobals::Ss2.offset(i as isize)).i = 0.0f64;
                                (*CGlobals::Hs2.offset(i as isize)).r = 0.0f64;
                                (*CGlobals::Hs2.offset(i as isize)).i = 0.0f64;
                                (*CGlobals::Cs2.offset(i as isize)).r = 0.0f64;
                                (*CGlobals::Cs2.offset(i as isize)).i = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                    MPI_Allreduce(
                        &raw mut CGlobals::na_rows2 as *const ::core::ffi::c_void,
                        &raw mut CGlobals::na_rows_max2 as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        MPI_MAX,
                        MPI_COMM_WORLD,
                    );
                    MPI_Allreduce(
                        &raw mut CGlobals::na_cols2 as *const ::core::ffi::c_void,
                        &raw mut CGlobals::na_cols_max2 as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        MPI_MAX,
                        MPI_COMM_WORLD,
                    );
                    CGlobals::Cs2 = malloc(
                        (::core::mem::size_of::<dcomplex>() as size_t)
                            .wrapping_mul(CGlobals::na_rows_max2 as size_t)
                            .wrapping_mul(CGlobals::na_cols_max2 as size_t),
                    ) as *mut dcomplex;
                    'port_c_scope_8929: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows_max2 * CGlobals::na_cols_max2 {
                            'port_c_scope_11633: {
                                (*CGlobals::Cs2.offset(i as isize)).r = 0.0f64;
                                (*CGlobals::Cs2.offset(i as isize)).i = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                    descinit_(
                        &raw mut CGlobals::descH2 as *mut ::core::ffi::c_int,
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::nblk2,
                        &raw mut CGlobals::nblk2,
                        &raw mut ZERO,
                        &raw mut ZERO,
                        &raw mut CGlobals::ictxt1_2,
                        &raw mut CGlobals::na_rows2,
                        &raw mut info,
                    );
                    descinit_(
                        &raw mut CGlobals::descC2 as *mut ::core::ffi::c_int,
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::nblk2,
                        &raw mut CGlobals::nblk2,
                        &raw mut ZERO,
                        &raw mut ZERO,
                        &raw mut CGlobals::ictxt1_2,
                        &raw mut CGlobals::na_rows2,
                        &raw mut info,
                    );
                    descinit_(
                        &raw mut CGlobals::descS2 as *mut ::core::ffi::c_int,
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::MatDim2,
                        &raw mut CGlobals::nblk2,
                        &raw mut CGlobals::nblk2,
                        &raw mut ZERO,
                        &raw mut ZERO,
                        &raw mut CGlobals::ictxt1_2,
                        &raw mut CGlobals::na_rows2,
                        &raw mut info,
                    );
                    let mut shift_i: ::core::ffi::c_int = 0;
                    let mut shift_j: ::core::ffi::c_int = 0;
                    let mut tmpHS: *mut ::core::ffi::c_double =
                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                    tmpHS = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(maxTNO as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_8936: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= CGlobals::SpinP_switch {
                            'port_c_scope_10479: {
                                if spin == 0 as ::core::ffi::c_int {
                                    'port_c_scope_11478: {
                                        shift_i = 0 as ::core::ffi::c_int;
                                        shift_j = 0 as ::core::ffi::c_int;
                                    }
                                } else if spin == 1 as ::core::ffi::c_int {
                                    'port_c_scope_11481: {
                                        shift_i = CGlobals::MatDim;
                                        shift_j = CGlobals::MatDim;
                                    }
                                } else if spin == 2 as ::core::ffi::c_int {
                                    'port_c_scope_11484: {
                                        shift_i = 0 as ::core::ffi::c_int;
                                        shift_j = CGlobals::MatDim;
                                    }
                                } else if spin == 3 as ::core::ffi::c_int {
                                    'port_c_scope_11487: {
                                        shift_i = 0 as ::core::ffi::c_int;
                                        shift_j = CGlobals::MatDim;
                                    }
                                }
                                'port_c_scope_10481: {
                                    ct_AN = 1 as ::core::ffi::c_int;
                                    while ct_AN <= CGlobals::atomnum {
                                        'port_c_scope_10485: {
                                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                            'port_c_scope_10487: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize)
                                                {
                                                    'port_c_scope_10491: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(ct_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Rn = *(*CGlobals::ncn
                                                            .offset(ct_AN as isize))
                                                        .offset(h_AN as isize);
                                                        TNO2 = *CGlobals::Total_NumOrbs
                                                            .offset(Gh_AN as isize);
                                                        l1 = *(*CGlobals::atv_ijk
                                                            .offset(Rn as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                        l2 = *(*CGlobals::atv_ijk
                                                            .offset(Rn as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                        l3 = *(*CGlobals::atv_ijk
                                                            .offset(Rn as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                        kRn = k1 * l1 as ::core::ffi::c_double
                                                            + k2 * l2 as ::core::ffi::c_double
                                                            + k3 * l3 as ::core::ffi::c_double;
                                                        si = sin(2.0f64 * PI * kRn);
                                                        co = cos(2.0f64 * PI * kRn);
                                                        'port_c_scope_10501: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_10505: {
                                                                    ig = *CGlobals::MP
                                                                        .offset(ct_AN as isize)
                                                                        + i
                                                                        + shift_i;
                                                                    brow2 = (ig
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / CGlobals::nblk2;
                                                                    prow2 =
                                                                        brow2 % CGlobals::np_rows2;
                                                                    'port_c_scope_11198: {
                                                                        fread(
                                                                            tmpHS as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            TNO2 as size_t,
                                                                            fp,
                                                                        );
                                                                        if conversionSwitch != 0 {
                                                                            'port_c_scope_11203: {
                                                                                let mut dATA: ::core::ffi::c_int = 0;
                                                                                'port_c_scope_11205: {
                                                                                    dATA = 0 as ::core::ffi::c_int;
                                                                                    while dATA
                                                                                        < TNO2
                                                                                    {
                                                                                        'port_c_scope_11209: {
                                                                                            let mut out: *mut ::core::ffi::c_char = tmpHS
                                                                                                .offset(dATA as isize) as *mut ::core::ffi::c_char;
                                                                                            let mut bYTE: ::core::ffi::c_int = 0;
                                                                                            'port_c_scope_11212: {
                                                                                                bYTE = 0 as ::core::ffi::c_int;
                                                                                                while (bYTE as usize)
                                                                                                    < (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                        .wrapping_div(2 as usize)
                                                                                                {
                                                                                                    'port_c_scope_11216: {
                                                                                                        let mut tmp: ::core::ffi::c_char = *out
                                                                                                            .offset(bYTE as isize);
                                                                                                        *out.offset(bYTE as isize) = *out
                                                                                                            .offset(
                                                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                                    .wrapping_sub(bYTE as usize)
                                                                                                                    .wrapping_sub(1 as usize) as isize,
                                                                                                            );
                                                                                                        *out
                                                                                                            .offset(
                                                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                                    .wrapping_sub(bYTE as usize)
                                                                                                                    .wrapping_sub(1 as usize) as isize,
                                                                                                            ) = tmp;
                                                                                                    }
                                                                                                    bYTE += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        dATA += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    'port_c_scope_10510: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < TNO2 {
                                                                            'port_c_scope_10880: {
                                                                                jg = *CGlobals::MP
                                                                                    .offset(
                                                                                    Gh_AN as isize,
                                                                                ) + j
                                                                                    + shift_j;
                                                                                bcol2 = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk2;
                                                                                pcol2 = bcol2
                                                                                    % CGlobals::np_cols2;
                                                                                if CGlobals::my_prow2 == prow2
                                                                                    && CGlobals::my_pcol2
                                                                                        == pcol2
                                                                                {
                                                                                    'port_c_scope_10886: {
                                                                                        il = (brow2 / CGlobals::np_rows2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                            + 1 as ::core::ffi::c_int;
                                                                                        jl = (bcol2 / CGlobals::np_cols2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                            + 1 as ::core::ffi::c_int;
                                                                                        if (CGlobals::my_prow2 + CGlobals::np_rows2) % CGlobals::np_rows2 >= brow2 % CGlobals::np_rows2 {
                                                                                            'port_c_scope_11073: {
                                                                                                if CGlobals::my_prow2 == prow2 {
                                                                                                    'port_c_scope_11084: {
                                                                                                        il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                il = il - CGlobals::nblk2;
                                                                                            }
                                                                                        }
                                                                                        if (CGlobals::my_pcol2 + CGlobals::np_cols2) % CGlobals::np_cols2 >= bcol2 % CGlobals::np_cols2 {
                                                                                            'port_c_scope_11026: {
                                                                                                if CGlobals::my_pcol2 == pcol2 {
                                                                                                    'port_c_scope_11037: {
                                                                                                        jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                jl = jl - CGlobals::nblk2;
                                                                                            }
                                                                                        }
                                                                                        if spin == 0 as ::core::ffi::c_int
                                                                                            || spin == 1 as ::core::ffi::c_int
                                                                                            || spin == 2 as ::core::ffi::c_int
                                                                                        {
                                                                                            'port_c_scope_10893: {
                                                                                                (*CGlobals::Hs2
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r += *tmpHS.offset(j as isize) * co;
                                                                                                (*CGlobals::Hs2
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i += *tmpHS.offset(j as isize) * si;
                                                                                            }
                                                                                        } else if spin == 3 as ::core::ffi::c_int {
                                                                                            'port_c_scope_10896: {
                                                                                                (*CGlobals::Hs2
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r -= *tmpHS.offset(j as isize) * si;
                                                                                                (*CGlobals::Hs2
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i += *tmpHS.offset(j as isize) * co;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                    if spin
                                                                        == 2 as ::core::ffi::c_int
                                                                        || spin == 3
                                                                            as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_10513: {
                                                                            shift_i = 0 as ::core::ffi::c_int;
                                                                            shift_j =
                                                                                CGlobals::MatDim;
                                                                            jg = *CGlobals::MP
                                                                                .offset(
                                                                                    ct_AN as isize,
                                                                                )
                                                                                + i
                                                                                + shift_i;
                                                                            bcol2 = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk2;
                                                                            pcol2 =
                                                                                bcol2 % CGlobals::np_cols2;
                                                                            'port_c_scope_10519: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < TNO2 {
                                                                                    'port_c_scope_10523: {
                                                                                        ig = *CGlobals::MP.offset(Gh_AN as isize) + j + shift_j;
                                                                                        brow2 = (ig - 1 as ::core::ffi::c_int) / CGlobals::nblk2;
                                                                                        prow2 = brow2 % CGlobals::np_rows2;
                                                                                        if CGlobals::my_prow2 == prow2 && CGlobals::my_pcol2 == pcol2 {
                                                                                            'port_c_scope_10529: {
                                                                                                il = (brow2 / CGlobals::np_rows2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                jl = (bcol2 / CGlobals::np_cols2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                if (CGlobals::my_prow2 + CGlobals::np_rows2) % CGlobals::np_rows2 >= brow2 % CGlobals::np_rows2 {
                                                                                                    'port_c_scope_10706: {
                                                                                                        if CGlobals::my_prow2 == prow2 {
                                                                                                            'port_c_scope_10717: {
                                                                                                                il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                            }
                                                                                                        }
                                                                                                        il = il - CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                if (CGlobals::my_pcol2 + CGlobals::np_cols2) % CGlobals::np_cols2 >= bcol2 % CGlobals::np_cols2 {
                                                                                                    'port_c_scope_10659: {
                                                                                                        if CGlobals::my_pcol2 == pcol2 {
                                                                                                            'port_c_scope_10670: {
                                                                                                                jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                            }
                                                                                                        }
                                                                                                        jl = jl - CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                if spin == 2 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_10536: {
                                                                                                        (*CGlobals::Hs2
                                                                                                            .offset(
                                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                                            ))
                                                                                                            .r += *tmpHS.offset(j as isize) * co;
                                                                                                        (*CGlobals::Hs2
                                                                                                            .offset(
                                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                                            ))
                                                                                                            .i -= *tmpHS.offset(j as isize) * si;
                                                                                                    }
                                                                                                } else if spin == 3 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_10539: {
                                                                                                        (*CGlobals::Hs2
                                                                                                            .offset(
                                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                                            ))
                                                                                                            .r += *tmpHS.offset(j as isize) * si;
                                                                                                        (*CGlobals::Hs2
                                                                                                            .offset(
                                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                                            ))
                                                                                                            .i -= *tmpHS.offset(j as isize) * co;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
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
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        ct_AN += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    'port_c_scope_8937: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= 2 as ::core::ffi::c_int {
                            'port_c_scope_9577: {
                                if spin == 0 as ::core::ffi::c_int {
                                    'port_c_scope_10426: {
                                        shift_i = 0 as ::core::ffi::c_int;
                                        shift_j = 0 as ::core::ffi::c_int;
                                    }
                                } else if spin == 1 as ::core::ffi::c_int {
                                    'port_c_scope_10429: {
                                        shift_i = CGlobals::MatDim;
                                        shift_j = CGlobals::MatDim;
                                    }
                                } else if spin == 2 as ::core::ffi::c_int {
                                    'port_c_scope_10432: {
                                        shift_i = 0 as ::core::ffi::c_int;
                                        shift_j = CGlobals::MatDim;
                                    }
                                }
                                'port_c_scope_9579: {
                                    ct_AN = 1 as ::core::ffi::c_int;
                                    while ct_AN <= CGlobals::atomnum {
                                        'port_c_scope_9583: {
                                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                            'port_c_scope_9585: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize)
                                                {
                                                    'port_c_scope_9589: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(ct_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Rn = *(*CGlobals::ncn
                                                            .offset(ct_AN as isize))
                                                        .offset(h_AN as isize);
                                                        TNO2 = *CGlobals::Total_NumOrbs
                                                            .offset(Gh_AN as isize);
                                                        l1 = *(*CGlobals::atv_ijk
                                                            .offset(Rn as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                        l2 = *(*CGlobals::atv_ijk
                                                            .offset(Rn as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                        l3 = *(*CGlobals::atv_ijk
                                                            .offset(Rn as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                        kRn = k1 * l1 as ::core::ffi::c_double
                                                            + k2 * l2 as ::core::ffi::c_double
                                                            + k3 * l3 as ::core::ffi::c_double;
                                                        si = sin(2.0f64 * PI * kRn);
                                                        co = cos(2.0f64 * PI * kRn);
                                                        'port_c_scope_9599: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_9603: {
                                                                    ig = *CGlobals::MP
                                                                        .offset(ct_AN as isize)
                                                                        + i
                                                                        + shift_i;
                                                                    brow2 = (ig
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / CGlobals::nblk2;
                                                                    prow2 =
                                                                        brow2 % CGlobals::np_rows2;
                                                                    'port_c_scope_10146: {
                                                                        fread(
                                                                            tmpHS as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            TNO2 as size_t,
                                                                            fp,
                                                                        );
                                                                        if conversionSwitch != 0 {
                                                                            'port_c_scope_10151: {
                                                                                let mut dATA: ::core::ffi::c_int = 0;
                                                                                'port_c_scope_10153: {
                                                                                    dATA = 0 as ::core::ffi::c_int;
                                                                                    while dATA
                                                                                        < TNO2
                                                                                    {
                                                                                        'port_c_scope_10157: {
                                                                                            let mut out: *mut ::core::ffi::c_char = tmpHS
                                                                                                .offset(dATA as isize) as *mut ::core::ffi::c_char;
                                                                                            let mut bYTE: ::core::ffi::c_int = 0;
                                                                                            'port_c_scope_10160: {
                                                                                                bYTE = 0 as ::core::ffi::c_int;
                                                                                                while (bYTE as usize)
                                                                                                    < (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                        .wrapping_div(2 as usize)
                                                                                                {
                                                                                                    'port_c_scope_10164: {
                                                                                                        let mut tmp: ::core::ffi::c_char = *out
                                                                                                            .offset(bYTE as isize);
                                                                                                        *out.offset(bYTE as isize) = *out
                                                                                                            .offset(
                                                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                                    .wrapping_sub(bYTE as usize)
                                                                                                                    .wrapping_sub(1 as usize) as isize,
                                                                                                            );
                                                                                                        *out
                                                                                                            .offset(
                                                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                                    .wrapping_sub(bYTE as usize)
                                                                                                                    .wrapping_sub(1 as usize) as isize,
                                                                                                            ) = tmp;
                                                                                                    }
                                                                                                    bYTE += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        dATA += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    'port_c_scope_9608: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < TNO2 {
                                                                            'port_c_scope_9906: {
                                                                                jg = *CGlobals::MP
                                                                                    .offset(
                                                                                    Gh_AN as isize,
                                                                                ) + j
                                                                                    + shift_j;
                                                                                bcol2 = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk2;
                                                                                pcol2 = bcol2
                                                                                    % CGlobals::np_cols2;
                                                                                if CGlobals::my_prow2 == prow2
                                                                                    && CGlobals::my_pcol2
                                                                                        == pcol2
                                                                                {
                                                                                    'port_c_scope_9912: {
                                                                                        il = (brow2 / CGlobals::np_rows2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                            + 1 as ::core::ffi::c_int;
                                                                                        jl = (bcol2 / CGlobals::np_cols2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                            + 1 as ::core::ffi::c_int;
                                                                                        if (CGlobals::my_prow2 + CGlobals::np_rows2) % CGlobals::np_rows2 >= brow2 % CGlobals::np_rows2 {
                                                                                            'port_c_scope_10021: {
                                                                                                if CGlobals::my_prow2 == prow2 {
                                                                                                    'port_c_scope_10032: {
                                                                                                        il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                il = il - CGlobals::nblk2;
                                                                                            }
                                                                                        }
                                                                                        if (CGlobals::my_pcol2 + CGlobals::np_cols2) % CGlobals::np_cols2 >= bcol2 % CGlobals::np_cols2 {
                                                                                            'port_c_scope_9974: {
                                                                                                if CGlobals::my_pcol2 == pcol2 {
                                                                                                    'port_c_scope_9985: {
                                                                                                        jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                jl = jl - CGlobals::nblk2;
                                                                                            }
                                                                                        }
                                                                                        (*CGlobals::Hs2
                                                                                            .offset(
                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .r -= *tmpHS.offset(j as isize) * si;
                                                                                        (*CGlobals::Hs2
                                                                                            .offset(
                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .i += *tmpHS.offset(j as isize) * co;
                                                                                    }
                                                                                }
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                    if spin
                                                                        == 2 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_9611: {
                                                                            shift_i = 0 as ::core::ffi::c_int;
                                                                            shift_j =
                                                                                CGlobals::MatDim;
                                                                            jg = *CGlobals::MP
                                                                                .offset(
                                                                                    ct_AN as isize,
                                                                                )
                                                                                + i
                                                                                + shift_i;
                                                                            bcol2 = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk2;
                                                                            pcol2 =
                                                                                bcol2 % CGlobals::np_cols2;
                                                                            'port_c_scope_9617: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < TNO2 {
                                                                                    'port_c_scope_9621: {
                                                                                        ig = *CGlobals::MP.offset(Gh_AN as isize) + j + shift_j;
                                                                                        brow2 = (ig - 1 as ::core::ffi::c_int) / CGlobals::nblk2;
                                                                                        prow2 = brow2 % CGlobals::np_rows2;
                                                                                        if CGlobals::my_prow2 == prow2 && CGlobals::my_pcol2 == pcol2 {
                                                                                            'port_c_scope_9627: {
                                                                                                il = (brow2 / CGlobals::np_rows2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                jl = (bcol2 / CGlobals::np_cols2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                if (CGlobals::my_prow2 + CGlobals::np_rows2) % CGlobals::np_rows2 >= brow2 % CGlobals::np_rows2 {
                                                                                                    'port_c_scope_9736: {
                                                                                                        if CGlobals::my_prow2 == prow2 {
                                                                                                            'port_c_scope_9747: {
                                                                                                                il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                            }
                                                                                                        }
                                                                                                        il = il - CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                if (CGlobals::my_pcol2 + CGlobals::np_cols2) % CGlobals::np_cols2 >= bcol2 % CGlobals::np_cols2 {
                                                                                                    'port_c_scope_9689: {
                                                                                                        if CGlobals::my_pcol2 == pcol2 {
                                                                                                            'port_c_scope_9700: {
                                                                                                                jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                            }
                                                                                                        }
                                                                                                        jl = jl - CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                (*CGlobals::Hs2
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r -= *tmpHS.offset(j as isize) * si;
                                                                                                (*CGlobals::Hs2
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i -= *tmpHS.offset(j as isize) * co;
                                                                                            }
                                                                                        }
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
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        ct_AN += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    'port_c_scope_8938: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_8957: {
                                TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                'port_c_scope_8959: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                        'port_c_scope_8963: {
                                            Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                                .offset(h_AN as isize);
                                            Rn = *(*CGlobals::ncn.offset(ct_AN as isize))
                                                .offset(h_AN as isize);
                                            TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                            kRn = k1 * l1 as ::core::ffi::c_double
                                                + k2 * l2 as ::core::ffi::c_double
                                                + k3 * l3 as ::core::ffi::c_double;
                                            si = sin(2.0f64 * PI * kRn);
                                            co = cos(2.0f64 * PI * kRn);
                                            'port_c_scope_8973: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < TNO1 {
                                                    'port_c_scope_8977: {
                                                        'port_c_scope_9316: {
                                                            fread(
                                                                tmpHS as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                TNO2 as size_t,
                                                                fp,
                                                            );
                                                            if conversionSwitch != 0 {
                                                                'port_c_scope_9321: {
                                                                    let mut dATA: ::core::ffi::c_int = 0;
                                                                    'port_c_scope_9323: {
                                                                        dATA =
                                                                            0 as ::core::ffi::c_int;
                                                                        while dATA < TNO2 {
                                                                            'port_c_scope_9327: {
                                                                                let mut out: *mut ::core::ffi::c_char = tmpHS
                                                                                    .offset(dATA as isize) as *mut ::core::ffi::c_char;
                                                                                let mut bYTE: ::core::ffi::c_int = 0;
                                                                                'port_c_scope_9330: {
                                                                                    bYTE = 0 as ::core::ffi::c_int;
                                                                                    while (bYTE as usize)
                                                                                        < (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                            .wrapping_div(2 as usize)
                                                                                    {
                                                                                        'port_c_scope_9334: {
                                                                                            let mut tmp: ::core::ffi::c_char = *out
                                                                                                .offset(bYTE as isize);
                                                                                            *out.offset(bYTE as isize) = *out
                                                                                                .offset(
                                                                                                    (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                        .wrapping_sub(bYTE as usize)
                                                                                                        .wrapping_sub(1 as usize) as isize,
                                                                                                );
                                                                                            *out
                                                                                                .offset(
                                                                                                    (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                        .wrapping_sub(bYTE as usize)
                                                                                                        .wrapping_sub(1 as usize) as isize,
                                                                                                ) = tmp;
                                                                                        }
                                                                                        bYTE += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            dATA += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        'port_c_scope_8979: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p <= 1 as ::core::ffi::c_int {
                                                                'port_c_scope_8983: {
                                                                    if p == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_9280: {
                                                                            shift_i = 0 as ::core::ffi::c_int;
                                                                            shift_j = 0 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if p
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_9283: {
                                                                            shift_i =
                                                                                CGlobals::MatDim;
                                                                            shift_j =
                                                                                CGlobals::MatDim;
                                                                        }
                                                                    }
                                                                    ig = *CGlobals::MP
                                                                        .offset(ct_AN as isize)
                                                                        + i
                                                                        + shift_i;
                                                                    brow2 = (ig
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / CGlobals::nblk2;
                                                                    prow2 =
                                                                        brow2 % CGlobals::np_rows2;
                                                                    'port_c_scope_8988: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < TNO2 {
                                                                            'port_c_scope_8992: {
                                                                                jg = *CGlobals::MP
                                                                                    .offset(
                                                                                    Gh_AN as isize,
                                                                                ) + j
                                                                                    + shift_j;
                                                                                bcol2 = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk2;
                                                                                pcol2 = bcol2
                                                                                    % CGlobals::np_cols2;
                                                                                if CGlobals::my_prow2 == prow2
                                                                                    && CGlobals::my_pcol2
                                                                                        == pcol2
                                                                                {
                                                                                    'port_c_scope_8998: {
                                                                                        il = (brow2 / CGlobals::np_rows2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                            + 1 as ::core::ffi::c_int;
                                                                                        jl = (bcol2 / CGlobals::np_cols2 + 1 as ::core::ffi::c_int) * CGlobals::nblk2
                                                                                            + 1 as ::core::ffi::c_int;
                                                                                        if (CGlobals::my_prow2 + CGlobals::np_rows2) % CGlobals::np_rows2 >= brow2 % CGlobals::np_rows2 {
                                                                                            'port_c_scope_9115: {
                                                                                                if CGlobals::my_prow2 == prow2 {
                                                                                                    'port_c_scope_9126: {
                                                                                                        il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                il = il - CGlobals::nblk2;
                                                                                            }
                                                                                        }
                                                                                        if (CGlobals::my_pcol2 + CGlobals::np_cols2) % CGlobals::np_cols2 >= bcol2 % CGlobals::np_cols2 {
                                                                                            'port_c_scope_9065: {
                                                                                                if CGlobals::my_pcol2 == pcol2 {
                                                                                                    'port_c_scope_9076: {
                                                                                                        jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk2;
                                                                                                    }
                                                                                                }
                                                                                                jl = jl - CGlobals::nblk2;
                                                                                            }
                                                                                        }
                                                                                        (*CGlobals::Ss2
                                                                                            .offset(
                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .r += *tmpHS.offset(j as isize) * co;
                                                                                        (*CGlobals::Ss2
                                                                                            .offset(
                                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows2 + il
                                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                                            ))
                                                                                            .i += *tmpHS.offset(j as isize) * si;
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
                                                    i += 1;
                                                }
                                            }
                                        }
                                        h_AN += 1;
                                    }
                                }
                            }
                            ct_AN += 1;
                        }
                    }
                    free(tmpHS as *mut ::core::ffi::c_void);
                    fclose(fp);
                }
            } else {
                'port_c_scope_8820: {
                    printf(
                        b"Failure of reading the scfout file (%s).\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *argv.offset(1 as ::core::ffi::c_int as isize),
                    );
                    fflush(CGlobals::stdout);
                    MPI_Abort(MPI_COMM_WORLD, 1 as ::core::ffi::c_int);
                }
            }
            first_flag = 0 as ::core::ffi::c_int;
        }
    } else if mode == Port_free_literal.as_ptr() as *mut ::core::ffi::c_char {
        'port_c_scope_8628: {
            free(CGlobals::Hs2 as *mut ::core::ffi::c_void);
            free(CGlobals::Cs2 as *mut ::core::ffi::c_void);
            free(CGlobals::Ss2 as *mut ::core::ffi::c_void);
            free(CGlobals::eval as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            'port_c_scope_8634: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_8755: {
                        free(*CGlobals::ncn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    ct_AN += 1;
                }
            }
            free(CGlobals::ncn as *mut ::core::ffi::c_void);
            'port_c_scope_8636: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_8725: {
                        free(*CGlobals::natn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    ct_AN += 1;
                }
            }
            free(CGlobals::natn as *mut ::core::ffi::c_void);
            free(CGlobals::FNAN as *mut ::core::ffi::c_void);
            free(CGlobals::Total_NumOrbs as *mut ::core::ffi::c_void);
            'port_c_scope_8640: {
                Rn = 0 as ::core::ffi::c_int;
                while Rn <= CGlobals::TCpyCell {
                    'port_c_scope_8684: {
                        free(*CGlobals::atv_ijk.offset(Rn as isize) as *mut ::core::ffi::c_void);
                    }
                    Rn += 1;
                }
            }
            free(CGlobals::atv_ijk as *mut ::core::ffi::c_void);
            'port_c_scope_8642: {
                Rn = 0 as ::core::ffi::c_int;
                while Rn <= CGlobals::TCpyCell {
                    'port_c_scope_8654: {
                        free(*CGlobals::atv.offset(Rn as isize) as *mut ::core::ffi::c_void);
                    }
                    Rn += 1;
                }
            }
            free(CGlobals::atv as *mut ::core::ffi::c_void);
        }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_predefined_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t,
        FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_min: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_max: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    pub static mut Ratomnum: ::core::ffi::c_int = 0;
    pub static mut Catomnum: ::core::ffi::c_int = 0;
    pub static mut Latomnum: ::core::ffi::c_int = 0;
    pub static mut atomnum: ::core::ffi::c_int = 0;
    pub static mut MatDim2: ::core::ffi::c_int = 0;
    pub static mut TCpyCell: ::core::ffi::c_int = 0;
    pub static mut SpinP_switch: ::core::ffi::c_int = 0;
    pub static mut MatDim: ::core::ffi::c_int = 0;
    pub static mut atv_ijk: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut FNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut MP: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut natn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut ncn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Total_NumOrbs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut atv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut eval: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut NBLK: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
    pub static mut np_cols2: ::core::ffi::c_int = 0;
    pub static mut na_rows_max2: ::core::ffi::c_int = 0;
    pub static mut na_rows2: ::core::ffi::c_int = 0;
    pub static mut na_cols2: ::core::ffi::c_int = 0;
    pub static mut nblk2: ::core::ffi::c_int = 0;
    pub static mut na_cols_max2: ::core::ffi::c_int = 0;
    pub static mut np_rows2: ::core::ffi::c_int = 0;
    pub static mut my_prow2: ::core::ffi::c_int = 0;
    pub static mut my_pcol2: ::core::ffi::c_int = 0;
    pub static mut ictxt1_2: ::core::ffi::c_int = 0;
    pub static mut bhandle1_2: ::core::ffi::c_int = 0;
    pub static mut descS2: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descH2: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descC2: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut Hs2: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut Ss2: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut Cs2: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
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
pub struct ompi_predefined_communicator_t {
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

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_MIN: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_min).cast();
pub const MPI_MAX: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_max).cast();

/// Rust-only storage of the original "set" literal at its call and comparison.
static Port_set_literal: [::core::ffi::c_char; 4] = [
    b's' as ::core::ffi::c_char,
    b'e' as ::core::ffi::c_char,
    b't' as ::core::ffi::c_char,
    0,
];
/// Rust-only storage of the original "free" literal at its call and comparison.
static Port_free_literal: [::core::ffi::c_char; 5] = [
    b'f' as ::core::ffi::c_char,
    b'r' as ::core::ffi::c_char,
    b'e' as ::core::ffi::c_char,
    b'e' as ::core::ffi::c_char,
    0,
];
pub const print_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
