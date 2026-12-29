// Original source: source/elpa_col.c.
// /*************************************************************************
//   elpa_col.c:
//
//   elpa_col.c is a program to read a file of *.scfout, and to diagonalize
//   the generalized eigenvalue problem within a collinear DFT calculation.
//
//   Usage: ./mpirun -np 10 ./elpa_col filename.scfout
//
//   Log of elpa_col.c:
//
//      15/Nov./2023  Released by T. Ozaki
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
    let mut spin: ::core::ffi::c_int = 0;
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
    spin = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_13166: {
            set_Ss_Hs(
                Port_set_literal.as_ptr() as *mut ::core::ffi::c_char,
                argv,
                spin,
                k1,
                k2,
                k3,
            );
            MPI_Comm_split(
                MPI_COMM_WORLD,
                CGlobals::my_pcol,
                CGlobals::my_prow,
                &raw mut mpi_comm_rows,
            );
            MPI_Comm_split(
                MPI_COMM_WORLD,
                CGlobals::my_prow,
                CGlobals::my_pcol,
                &raw mut mpi_comm_cols,
            );
            mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
            mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
            if scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_13718: {
                    solve_evp_complex_(
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::MatDim,
                        CGlobals::Ss,
                        &raw mut CGlobals::na_rows,
                        *CGlobals::eval.offset(spin as isize),
                        CGlobals::Cs,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                    );
                }
            } else if scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                'port_c_scope_13721: {
                    let mut mpiworld: ::core::ffi::c_int = 0;
                    mpiworld = MPI_Comm_c2f(MPI_COMM_WORLD);
                    elpa_solve_evp_complex_2stage_double_impl_(
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::MatDim,
                        CGlobals::Ss,
                        &raw mut CGlobals::na_rows,
                        *CGlobals::eval.offset(spin as isize),
                        CGlobals::Cs,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::na_cols,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                        &raw mut mpiworld,
                    );
                }
            }
            'port_c_scope_13178: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::MatDim {
                    'port_c_scope_13682: {
                        *(*CGlobals::eval.offset(spin as isize)).offset(i as isize) = 1.0f64
                            / sqrt(*(*CGlobals::eval.offset(spin as isize)).offset(i as isize));
                    }
                    i += 1;
                }
            }
            'port_c_scope_13179: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows {
                    'port_c_scope_13542: {
                        'port_c_scope_13543: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols {
                                'port_c_scope_13547: {
                                    jg = CGlobals::np_cols * CGlobals::nblk * (j / CGlobals::nblk)
                                        + j % CGlobals::nblk
                                        + (CGlobals::np_cols + CGlobals::my_pcol)
                                            % CGlobals::np_cols
                                            * CGlobals::nblk;
                                    (*CGlobals::Ss.offset((j * CGlobals::na_rows + i) as isize))
                                        .r = (*CGlobals::Cs
                                        .offset((j * CGlobals::na_rows + i) as isize))
                                    .r * *(*CGlobals::eval.offset(spin as isize))
                                        .offset(jg as isize);
                                    (*CGlobals::Ss.offset((j * CGlobals::na_rows + i) as isize))
                                        .i = (*CGlobals::Cs
                                        .offset((j * CGlobals::na_rows + i) as isize))
                                    .i * *(*CGlobals::eval.offset(spin as isize))
                                        .offset(jg as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_13180: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                    'port_c_scope_13509: {
                        (*CGlobals::Cs.offset(i as isize)).r = 0.0f64;
                        (*CGlobals::Cs.offset(i as isize)).i = 0.0f64;
                    }
                    i += 1;
                }
            }
            Cblacs_barrier(
                CGlobals::ictxt2,
                b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
            pzgemm_(
                b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut CGlobals::MatDim,
                &raw mut CGlobals::MatDim,
                &raw mut CGlobals::MatDim,
                &raw mut alpha,
                CGlobals::Hs,
                &raw mut ONE,
                &raw mut ONE,
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                CGlobals::Ss,
                &raw mut ONE,
                &raw mut ONE,
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                &raw mut beta,
                CGlobals::Cs,
                &raw mut ONE,
                &raw mut ONE,
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
            );
            'port_c_scope_13183: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows * CGlobals::na_cols {
                    'port_c_scope_13425: {
                        (*CGlobals::Hs.offset(i as isize)).r = 0.0f64;
                        (*CGlobals::Hs.offset(i as isize)).i = 0.0f64;
                    }
                    i += 1;
                }
            }
            Cblacs_barrier(
                CGlobals::ictxt2,
                b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
            pzgemm_(
                b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut CGlobals::MatDim,
                &raw mut CGlobals::MatDim,
                &raw mut CGlobals::MatDim,
                &raw mut alpha,
                CGlobals::Ss,
                &raw mut ONE,
                &raw mut ONE,
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                CGlobals::Cs,
                &raw mut ONE,
                &raw mut ONE,
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                &raw mut beta,
                CGlobals::Hs,
                &raw mut ONE,
                &raw mut ONE,
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
            );
            if scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_13266: {
                    solve_evp_complex_(
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::MatDim,
                        CGlobals::Hs,
                        &raw mut CGlobals::na_rows,
                        *CGlobals::eval.offset(spin as isize),
                        CGlobals::Cs,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                    );
                }
            } else if scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                'port_c_scope_13269: {
                    let mut mpiworld: ::core::ffi::c_int = 0;
                    mpiworld = MPI_Comm_c2f(MPI_COMM_WORLD);
                    elpa_solve_evp_complex_2stage_double_impl_(
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::MatDim,
                        CGlobals::Hs,
                        &raw mut CGlobals::na_rows,
                        *CGlobals::eval.offset(spin as isize),
                        CGlobals::Cs,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::na_cols,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                        &raw mut mpiworld,
                    );
                }
            }
            if myid == 0 as ::core::ffi::c_int {
                'port_c_scope_13223: {
                    'port_c_scope_13224: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::MatDim {
                            'port_c_scope_13228: {
                                printf(
                                    b"spin=%2d i=%2d eigenvalues=%15.12f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    spin,
                                    i + 1 as ::core::ffi::c_int,
                                    *(*CGlobals::eval.offset(spin as isize)).offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                }
            }
            MPI_Comm_free(&raw mut mpi_comm_rows);
            MPI_Comm_free(&raw mut mpi_comm_cols);
            if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int && spin == 0 as ::core::ffi::c_int
            {
                'port_c_scope_13192: {
                    spin += 1;
                }
            } else {
                'port_c_scope_13193: {
                    po = 1 as ::core::ffi::c_int;
                }
            }
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    set_Ss_Hs(
        Port_free_literal.as_ptr() as *mut ::core::ffi::c_char,
        argv,
        spin,
        k1,
        k2,
        k3,
    );
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn set_Ss_Hs(
    mut mode: *mut ::core::ffi::c_char,
    mut argv: *mut *mut ::core::ffi::c_char,
    mut spin_index: ::core::ffi::c_int,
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
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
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
        'port_c_scope_8626: {
            fp = fopen(
                *argv.offset(1 as ::core::ffi::c_int as isize),
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_8848: {
                    setvbuf(
                        fp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    if myid == 0 as ::core::ffi::c_int {
                        'port_c_scope_12996: {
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
                        'port_c_scope_12819: {
                            conversionSwitch = 1 as ::core::ffi::c_int;
                            let mut i: ::core::ffi::c_int = 0;
                            'port_c_scope_12827: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 6 as ::core::ffi::c_int {
                                    'port_c_scope_12887: {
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
                                        'port_c_scope_12892: {
                                            j = 0 as ::core::ffi::c_int;
                                            while (j as usize)
                                                < ::core::mem::size_of::<::core::ffi::c_int>()
                                                    as usize
                                            {
                                                'port_c_scope_12896: {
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
                                'port_c_scope_12830: {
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
                        'port_c_scope_12820: {
                            conversionSwitch = 0 as ::core::ffi::c_int;
                        }
                    }
                    CGlobals::atomnum = i_vec[0 as ::core::ffi::c_int as usize];
                    CGlobals::SpinP_switch =
                        i_vec[1 as ::core::ffi::c_int as usize] % 4 as ::core::ffi::c_int;
                    version = i_vec[1 as ::core::ffi::c_int as usize] / 4 as ::core::ffi::c_int;
                    let mut openmxVersion: *mut ::core::ffi::c_char =
                        ::core::ptr::null_mut::<::core::ffi::c_char>();
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_12767: {
                            if myid == 0 as ::core::ffi::c_int {
                                'port_c_scope_12779: {
                                    printf(
                                        b"The code is valid for the collinear case.\n\0"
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
                        'port_c_scope_12717: {
                            openmxVersion = b"3.7, 3.8 or an older distribution\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    } else if version == 1 as ::core::ffi::c_int {
                        'port_c_scope_12720: {
                            openmxVersion = b"3.7.x (for development of HWC)\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    } else if version == 2 as ::core::ffi::c_int {
                        'port_c_scope_12723: {
                            openmxVersion = b"3.7.x (for development of HWF)\0" as *const u8
                                as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    } else if version == 3 as ::core::ffi::c_int {
                        'port_c_scope_12726: {
                            openmxVersion = b"3.9\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char;
                        }
                    }
                    if version != SCFOUT_VERSION {
                        'port_c_scope_12677: {
                            if myid == 0 as ::core::ffi::c_int {
                                'port_c_scope_12691: {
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
                        'port_c_scope_12672: {}
                    }
                    CGlobals::Catomnum = i_vec[2 as ::core::ffi::c_int as usize];
                    CGlobals::Latomnum = i_vec[3 as ::core::ffi::c_int as usize];
                    CGlobals::Ratomnum = i_vec[4 as ::core::ffi::c_int as usize];
                    CGlobals::TCpyCell = i_vec[5 as ::core::ffi::c_int as usize];
                    'port_c_scope_12542: {
                        fread(
                            &raw mut i_vec as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            1 as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12547: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12549: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 1 as ::core::ffi::c_int {
                                        'port_c_scope_12553: {
                                            let mut out: *mut ::core::ffi::c_char = (&raw mut i_vec
                                                as *mut ::core::ffi::c_int)
                                                .offset(dATA as isize)
                                                as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12556: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while (bYTE as usize)
                                                    < (::core::mem::size_of::<::core::ffi::c_int>()
                                                        as usize)
                                                        .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12560: {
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
                        'port_c_scope_12487: {
                            CGlobals::atv = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_12489: {
                                Rn = 0 as ::core::ffi::c_int;
                                while Rn <= CGlobals::TCpyCell {
                                    'port_c_scope_12493: {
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
                    'port_c_scope_8907: {
                        Rn = 0 as ::core::ffi::c_int;
                        while Rn <= CGlobals::TCpyCell {
                            'port_c_scope_12367: {
                                'port_c_scope_12369: {
                                    fread(
                                        *CGlobals::atv.offset(Rn as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        4 as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_12374: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_12376: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_12380: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::atv.offset(Rn as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_12383: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_12387: {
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
                        'port_c_scope_12319: {
                            CGlobals::atv_ijk = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            'port_c_scope_12321: {
                                Rn = 0 as ::core::ffi::c_int;
                                while Rn <= CGlobals::TCpyCell {
                                    'port_c_scope_12325: {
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
                    'port_c_scope_8909: {
                        Rn = 0 as ::core::ffi::c_int;
                        while Rn <= CGlobals::TCpyCell {
                            'port_c_scope_12199: {
                                'port_c_scope_12201: {
                                    fread(
                                        *CGlobals::atv_ijk.offset(Rn as isize)
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        4 as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_12206: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_12208: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_12212: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::atv_ijk.offset(Rn as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_12215: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_12219: {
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
                        'port_c_scope_12164: {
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
                    'port_c_scope_12049: {
                        fread(
                            p_vec as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            CGlobals::atomnum as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_12054: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_12056: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < CGlobals::atomnum {
                                        'port_c_scope_12060: {
                                            let mut out: *mut ::core::ffi::c_char = p_vec
                                                .offset(dATA as isize)
                                                as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_12063: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while (bYTE as usize)
                                                    < (::core::mem::size_of::<::core::ffi::c_int>()
                                                        as usize)
                                                        .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_12067: {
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
                    'port_c_scope_8914: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_12019: {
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
                    'port_c_scope_11896: {
                        fread(
                            p_vec as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            CGlobals::atomnum as size_t,
                            fp,
                        );
                        if conversionSwitch != 0 {
                            'port_c_scope_11901: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_11903: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < CGlobals::atomnum {
                                        'port_c_scope_11907: {
                                            let mut out: *mut ::core::ffi::c_char = p_vec
                                                .offset(dATA as isize)
                                                as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_11910: {
                                                bYTE = 0 as ::core::ffi::c_int;
                                                while (bYTE as usize)
                                                    < (::core::mem::size_of::<::core::ffi::c_int>()
                                                        as usize)
                                                        .wrapping_div(2 as usize)
                                                {
                                                    'port_c_scope_11914: {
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
                    'port_c_scope_8919: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_11866: {
                                *CGlobals::FNAN.offset(ct_AN as isize) =
                                    *p_vec.offset((ct_AN - 1 as ::core::ffi::c_int) as isize);
                            }
                            ct_AN += 1;
                        }
                    }
                    free(p_vec as *mut ::core::ffi::c_void);
                    if first_flag != 0 {
                        'port_c_scope_11752: {
                            CGlobals::natn = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            'port_c_scope_11754: {
                                ct_AN = 0 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_11809: {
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
                            'port_c_scope_11756: {
                                ct_AN = 0 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_11760: {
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
                    'port_c_scope_8922: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_11618: {
                                'port_c_scope_11620: {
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
                                        'port_c_scope_11625: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_11627: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA
                                                    < *CGlobals::FNAN.offset(ct_AN as isize)
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_11631: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::natn.offset(ct_AN as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_11634: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_11638: {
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
                    'port_c_scope_8923: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_11482: {
                                'port_c_scope_11484: {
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
                                        'port_c_scope_11489: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_11491: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA
                                                    < *CGlobals::FNAN.offset(ct_AN as isize)
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_11495: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (*CGlobals::ncn.offset(ct_AN as isize))
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_11498: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_11502: {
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
                    'port_c_scope_11372: {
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
                            'port_c_scope_11377: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_11379: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_11383: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::tv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_11386: {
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
                                                    'port_c_scope_11390: {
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
                    'port_c_scope_11265: {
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
                            'port_c_scope_11270: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_11272: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_11276: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::tv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_11279: {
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
                                                    'port_c_scope_11283: {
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
                    'port_c_scope_11158: {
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
                            'port_c_scope_11163: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_11165: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_11169: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::tv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_11172: {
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
                                                    'port_c_scope_11176: {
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
                    'port_c_scope_11051: {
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
                            'port_c_scope_11056: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_11058: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_11062: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::rtv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_11065: {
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
                                                    'port_c_scope_11069: {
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
                    'port_c_scope_10944: {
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
                            'port_c_scope_10949: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_10951: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_10955: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::rtv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_10958: {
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
                                                    'port_c_scope_10962: {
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
                    'port_c_scope_10836: {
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
                            'port_c_scope_10841: {
                                let mut dATA: ::core::ffi::c_int = 0;
                                'port_c_scope_10843: {
                                    dATA = 0 as ::core::ffi::c_int;
                                    while dATA < 4 as ::core::ffi::c_int {
                                        'port_c_scope_10847: {
                                            let mut out: *mut ::core::ffi::c_char =
                                                (&raw mut *(&raw mut CGlobals::rtv
                                                    as *mut [::core::ffi::c_double; 4])
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double)
                                                    .offset(dATA as isize)
                                                    as *mut ::core::ffi::c_char;
                                            let mut bYTE: ::core::ffi::c_int = 0;
                                            'port_c_scope_10850: {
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
                                                    'port_c_scope_10854: {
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
                    'port_c_scope_8930: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_10723: {
                                'port_c_scope_10725: {
                                    fread(
                                        &raw mut d_vec as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        4 as size_t,
                                        fp,
                                    );
                                    if conversionSwitch != 0 {
                                        'port_c_scope_10730: {
                                            let mut dATA: ::core::ffi::c_int = 0;
                                            'port_c_scope_10732: {
                                                dATA = 0 as ::core::ffi::c_int;
                                                while dATA < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_10736: {
                                                        let mut out: *mut ::core::ffi::c_char =
                                                            (&raw mut d_vec
                                                                as *mut ::core::ffi::c_double)
                                                                .offset(dATA as isize)
                                                                as *mut ::core::ffi::c_char;
                                                        let mut bYTE: ::core::ffi::c_int = 0;
                                                        'port_c_scope_10739: {
                                                            bYTE = 0 as ::core::ffi::c_int;
                                                            while (bYTE as usize)
                                                                < (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as usize)
                                                                    .wrapping_div(2 as usize)
                                                            {
                                                                'port_c_scope_10743: {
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
                        'port_c_scope_10703: {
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
                    'port_c_scope_8935: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_10648: {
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
                    if first_flag != 0 {
                        'port_c_scope_10593: {
                            CGlobals::eval = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_10595: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                    'port_c_scope_10599: {
                                        let fresh4 = &raw mut *CGlobals::eval.offset(i as isize);
                                        *fresh4 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (CGlobals::MatDim + 3 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    CGlobals::np_cols =
                        sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    while !(numprocs % CGlobals::np_cols == 0 as ::core::ffi::c_int) {
                        CGlobals::np_cols -= 1;
                        if !(CGlobals::np_cols >= 2 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    CGlobals::np_rows = numprocs / CGlobals::np_cols;
                    nblk_m = CGlobals::NBLK;
                    while (nblk_m * CGlobals::np_rows > CGlobals::MatDim
                        || nblk_m * CGlobals::np_cols > CGlobals::MatDim)
                        && nblk_m > 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_10523: {
                            nblk_m /= 2 as ::core::ffi::c_int;
                        }
                    }
                    if nblk_m < 1 as ::core::ffi::c_int {
                        nblk_m = 1 as ::core::ffi::c_int;
                    }
                    MPI_Allreduce(
                        &raw mut nblk_m as *const ::core::ffi::c_void,
                        &raw mut CGlobals::nblk as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        MPI_MIN,
                        MPI_COMM_WORLD,
                    );
                    CGlobals::my_prow = myid / CGlobals::np_cols;
                    CGlobals::my_pcol = myid % CGlobals::np_cols;
                    CGlobals::na_rows = numroc_(
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::my_prow,
                        &raw mut ZERO,
                        &raw mut CGlobals::np_rows,
                    );
                    CGlobals::na_cols = numroc_(
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::my_pcol,
                        &raw mut ZERO,
                        &raw mut CGlobals::np_cols,
                    );
                    CGlobals::bhandle2 = Csys2blacs_handle(MPI_COMM_WORLD);
                    CGlobals::ictxt2 = CGlobals::bhandle2;
                    Cblacs_gridinit(
                        &raw mut CGlobals::ictxt2,
                        b"Row\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        CGlobals::np_rows,
                        CGlobals::np_cols,
                    );
                    if first_flag != 0 {
                        'port_c_scope_10370: {
                            CGlobals::Ss = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::na_rows as size_t)
                                    .wrapping_mul(CGlobals::na_cols as size_t),
                            ) as *mut dcomplex;
                            CGlobals::Hs = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::na_rows as size_t)
                                    .wrapping_mul(CGlobals::na_cols as size_t),
                            ) as *mut dcomplex;
                        }
                    }
                    'port_c_scope_8952: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows * CGlobals::na_cols {
                            'port_c_scope_10321: {
                                (*CGlobals::Ss.offset(i as isize)).r = 0.0f64;
                                (*CGlobals::Ss.offset(i as isize)).i = 0.0f64;
                                (*CGlobals::Hs.offset(i as isize)).r = 0.0f64;
                                (*CGlobals::Hs.offset(i as isize)).i = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                    MPI_Allreduce(
                        &raw mut CGlobals::na_rows as *const ::core::ffi::c_void,
                        &raw mut CGlobals::na_rows_max as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        MPI_MAX,
                        MPI_COMM_WORLD,
                    );
                    MPI_Allreduce(
                        &raw mut CGlobals::na_cols as *const ::core::ffi::c_void,
                        &raw mut CGlobals::na_cols_max as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_INT,
                        MPI_MAX,
                        MPI_COMM_WORLD,
                    );
                    if first_flag != 0 {
                        'port_c_scope_10233: {
                            CGlobals::Cs = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                                    .wrapping_mul(CGlobals::na_cols_max as size_t),
                            ) as *mut dcomplex;
                        }
                    }
                    'port_c_scope_8956: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                            'port_c_scope_10202: {
                                (*CGlobals::Cs.offset(i as isize)).r = 0.0f64;
                                (*CGlobals::Cs.offset(i as isize)).i = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                    descinit_(
                        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::nblk,
                        &raw mut ZERO,
                        &raw mut ZERO,
                        &raw mut CGlobals::ictxt2,
                        &raw mut CGlobals::na_rows,
                        &raw mut info,
                    );
                    descinit_(
                        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::nblk,
                        &raw mut ZERO,
                        &raw mut ZERO,
                        &raw mut CGlobals::ictxt2,
                        &raw mut CGlobals::na_rows,
                        &raw mut info,
                    );
                    descinit_(
                        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::MatDim,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::nblk,
                        &raw mut ZERO,
                        &raw mut ZERO,
                        &raw mut CGlobals::ictxt2,
                        &raw mut CGlobals::na_rows,
                        &raw mut info,
                    );
                    let mut tmpHS: *mut ::core::ffi::c_double =
                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                    tmpHS = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(maxTNO as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_8962: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= CGlobals::SpinP_switch {
                            'port_c_scope_9550: {
                                'port_c_scope_9551: {
                                    ct_AN = 1 as ::core::ffi::c_int;
                                    while ct_AN <= CGlobals::atomnum {
                                        'port_c_scope_9555: {
                                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                            'port_c_scope_9557: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize)
                                                {
                                                    'port_c_scope_9561: {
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
                                                        'port_c_scope_9571: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_9575: {
                                                                    ig = *CGlobals::MP
                                                                        .offset(ct_AN as isize)
                                                                        + i;
                                                                    brow = (ig
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / CGlobals::nblk;
                                                                    prow = brow % CGlobals::np_rows;
                                                                    'port_c_scope_9829: {
                                                                        fread(
                                                                            tmpHS as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            TNO2 as size_t,
                                                                            fp,
                                                                        );
                                                                        if conversionSwitch != 0 {
                                                                            'port_c_scope_9834: {
                                                                                let mut dATA: ::core::ffi::c_int = 0;
                                                                                'port_c_scope_9836: {
                                                                                    dATA = 0 as ::core::ffi::c_int;
                                                                                    while dATA
                                                                                        < TNO2
                                                                                    {
                                                                                        'port_c_scope_9840: {
                                                                                            let mut out: *mut ::core::ffi::c_char = tmpHS
                                                                                                .offset(dATA as isize) as *mut ::core::ffi::c_char;
                                                                                            let mut bYTE: ::core::ffi::c_int = 0;
                                                                                            'port_c_scope_9843: {
                                                                                                bYTE = 0 as ::core::ffi::c_int;
                                                                                                while (bYTE as usize)
                                                                                                    < (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                                        .wrapping_div(2 as usize)
                                                                                                {
                                                                                                    'port_c_scope_9847: {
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
                                                                    if spin == spin_index {
                                                                        'port_c_scope_9582: {
                                                                            'port_c_scope_9583: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < TNO2 {
                                                                                    'port_c_scope_9587: {
                                                                                        jg = *CGlobals::MP.offset(Gh_AN as isize) + j;
                                                                                        bcol = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk;
                                                                                        pcol = bcol % CGlobals::np_cols;
                                                                                        if CGlobals::my_prow == prow && CGlobals::my_pcol == pcol {
                                                                                            'port_c_scope_9593: {
                                                                                                il = (brow / CGlobals::np_rows + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                jl = (bcol / CGlobals::np_cols + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                if (CGlobals::my_prow + CGlobals::np_rows) % CGlobals::np_rows >= brow % CGlobals::np_rows {
                                                                                                    'port_c_scope_9702: {
                                                                                                        if CGlobals::my_prow == prow {
                                                                                                            'port_c_scope_9713: {
                                                                                                                il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                            }
                                                                                                        }
                                                                                                        il = il - CGlobals::nblk;
                                                                                                    }
                                                                                                }
                                                                                                if (CGlobals::my_pcol + CGlobals::np_cols) % CGlobals::np_cols >= bcol % CGlobals::np_cols {
                                                                                                    'port_c_scope_9655: {
                                                                                                        if CGlobals::my_pcol == pcol {
                                                                                                            'port_c_scope_9666: {
                                                                                                                jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                            }
                                                                                                        }
                                                                                                        jl = jl - CGlobals::nblk;
                                                                                                    }
                                                                                                }
                                                                                                (*CGlobals::Hs
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r += *tmpHS.offset(j as isize) * co;
                                                                                                (*CGlobals::Hs
                                                                                                    .offset(
                                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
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
                    'port_c_scope_8963: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_8982: {
                                TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                'port_c_scope_8984: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                        'port_c_scope_8988: {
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
                                            'port_c_scope_8998: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < TNO1 {
                                                    'port_c_scope_9002: {
                                                        ig = *CGlobals::MP.offset(ct_AN as isize)
                                                            + i;
                                                        brow = (ig - 1 as ::core::ffi::c_int)
                                                            / CGlobals::nblk;
                                                        prow = brow % CGlobals::np_rows;
                                                        'port_c_scope_9261: {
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
                                                                'port_c_scope_9266: {
                                                                    let mut dATA: ::core::ffi::c_int = 0;
                                                                    'port_c_scope_9268: {
                                                                        dATA =
                                                                            0 as ::core::ffi::c_int;
                                                                        while dATA < TNO2 {
                                                                            'port_c_scope_9272: {
                                                                                let mut out: *mut ::core::ffi::c_char = tmpHS
                                                                                    .offset(dATA as isize) as *mut ::core::ffi::c_char;
                                                                                let mut bYTE: ::core::ffi::c_int = 0;
                                                                                'port_c_scope_9275: {
                                                                                    bYTE = 0 as ::core::ffi::c_int;
                                                                                    while (bYTE as usize)
                                                                                        < (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                                                                            .wrapping_div(2 as usize)
                                                                                    {
                                                                                        'port_c_scope_9279: {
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
                                                        'port_c_scope_9007: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < TNO2 {
                                                                'port_c_scope_9011: {
                                                                    jg = *CGlobals::MP
                                                                        .offset(Gh_AN as isize)
                                                                        + j;
                                                                    bcol = (jg
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / CGlobals::nblk;
                                                                    pcol = bcol % CGlobals::np_cols;
                                                                    if CGlobals::my_prow == prow
                                                                        && CGlobals::my_pcol == pcol
                                                                    {
                                                                        'port_c_scope_9017: {
                                                                            il = (brow / CGlobals::np_rows + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                + 1 as ::core::ffi::c_int;
                                                                            jl = (bcol / CGlobals::np_cols + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                + 1 as ::core::ffi::c_int;
                                                                            if (CGlobals::my_prow + CGlobals::np_rows)
                                                                                % CGlobals::np_rows
                                                                                >= brow % CGlobals::np_rows
                                                                            {
                                                                                'port_c_scope_9134: {
                                                                                    if CGlobals::my_prow
                                                                                        == prow
                                                                                    {
                                                                                        'port_c_scope_9145: {
                                                                                            il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    il = il - CGlobals::nblk;
                                                                                }
                                                                            }
                                                                            if (CGlobals::my_pcol + CGlobals::np_cols)
                                                                                % CGlobals::np_cols
                                                                                >= bcol % CGlobals::np_cols
                                                                            {
                                                                                'port_c_scope_9084: {
                                                                                    if CGlobals::my_pcol
                                                                                        == pcol
                                                                                    {
                                                                                        'port_c_scope_9095: {
                                                                                            jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    jl = jl - CGlobals::nblk;
                                                                                }
                                                                            }
                                                                            (*CGlobals::Ss
                                                                                .offset(
                                                                                    ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r += *tmpHS.offset(j as isize) * co;
                                                                            (*CGlobals::Ss
                                                                                .offset(
                                                                                    ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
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
                'port_c_scope_8849: {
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
        'port_c_scope_8629: {
            free(CGlobals::Cs as *mut ::core::ffi::c_void);
            free(CGlobals::Hs as *mut ::core::ffi::c_void);
            free(CGlobals::Ss as *mut ::core::ffi::c_void);
            'port_c_scope_8633: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_8792: {
                        free(*CGlobals::eval.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::eval as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            'port_c_scope_8636: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_8757: {
                        free(*CGlobals::ncn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    ct_AN += 1;
                }
            }
            free(CGlobals::ncn as *mut ::core::ffi::c_void);
            'port_c_scope_8638: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_8727: {
                        free(*CGlobals::natn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    ct_AN += 1;
                }
            }
            free(CGlobals::natn as *mut ::core::ffi::c_void);
            free(CGlobals::FNAN as *mut ::core::ffi::c_void);
            free(CGlobals::Total_NumOrbs as *mut ::core::ffi::c_void);
            'port_c_scope_8642: {
                Rn = 0 as ::core::ffi::c_int;
                while Rn <= CGlobals::TCpyCell {
                    'port_c_scope_8686: {
                        free(*CGlobals::atv_ijk.offset(Rn as isize) as *mut ::core::ffi::c_void);
                    }
                    Rn += 1;
                }
            }
            free(CGlobals::atv_ijk as *mut ::core::ffi::c_void);
            'port_c_scope_8644: {
                Rn = 0 as ::core::ffi::c_int;
                while Rn <= CGlobals::TCpyCell {
                    'port_c_scope_8656: {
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
    pub static mut MatDim: ::core::ffi::c_int = 0;
    pub static mut TCpyCell: ::core::ffi::c_int = 0;
    pub static mut SpinP_switch: ::core::ffi::c_int = 0;
    pub static mut MP: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut atv_ijk: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut natn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut ncn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Total_NumOrbs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut FNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut atv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut eval: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut NBLK: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
    pub static mut np_cols: ::core::ffi::c_int = 0;
    pub static mut na_cols_max: ::core::ffi::c_int = 0;
    pub static mut na_rows_max: ::core::ffi::c_int = 0;
    pub static mut na_cols: ::core::ffi::c_int = 0;
    pub static mut np_rows: ::core::ffi::c_int = 0;
    pub static mut nblk: ::core::ffi::c_int = 0;
    pub static mut na_rows: ::core::ffi::c_int = 0;
    pub static mut my_pcol: ::core::ffi::c_int = 0;
    pub static mut my_prow: ::core::ffi::c_int = 0;
    pub static mut ictxt1: ::core::ffi::c_int = 0;
    pub static mut bhandle2: ::core::ffi::c_int = 0;
    pub static mut bhandle1: ::core::ffi::c_int = 0;
    pub static mut ictxt2: ::core::ffi::c_int = 0;
    pub static mut descS: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descH: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descC: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut Ss: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut Hs: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut Cs: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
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
