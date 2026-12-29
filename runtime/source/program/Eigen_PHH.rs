// Original source: source/Eigen_PHH.c.
// /**********************************************************************
//     Eigen_PHH.c:
//
//     Eigen_PHH.c is a MPI parallelized subroutine to solve a standard
//     eigenvalue problem with a Hermite complex matrix using Householder
//     method and lapack's dstegr_() or dstedc_().
//
//     Log of Eigen_PHH.c:
//
//        Dec/14/2004  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn EigenBand_lapack(
        A: *mut *mut dcomplex,
        W: *mut ::core::ffi::c_double,
        N0: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        ev_flag: ::core::ffi::c_int,
    );
    fn BroadCast_ComplexMatrix(
        MPI_Current_Comm_WD: MPI_Comm,
        Mat: *mut *mut dcomplex,
        n: ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        ie1: *mut ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        numprocs: ::core::ffi::c_int,
        stat_send: *mut MPI_Status,
        request_send: *mut MPI_Request,
        request_recv: *mut MPI_Request,
    );
    fn lapack_dstedc2(
        N: INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        W: *mut ::core::ffi::c_double,
        ev: *mut *mut dcomplex,
    );
    fn lapack_dstegr2(
        N: INTEGER,
        EVmax: INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        W: *mut ::core::ffi::c_double,
        ev: *mut *mut dcomplex,
    );
    fn lapack_dstevx2(
        N: INTEGER,
        EVmax: INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        W: *mut ::core::ffi::c_double,
        ev: *mut *mut dcomplex,
        ev_flag: ::core::ffi::c_int,
    );
    fn lapack_dstevx5(
        N: INTEGER,
        IL: INTEGER,
        IU: INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        W: *mut ::core::ffi::c_double,
        ev: *mut *mut dcomplex,
        ev_flag: ::core::ffi::c_int,
    );
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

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
    fn MPI_Comm_c2f(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_split(
        comm: MPI_Comm,
        color: ::core::ffi::c_int,
        key: ::core::ffi::c_int,
        newcomm: *mut MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Irecv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        request: *mut MPI_Request,
    ) -> ::core::ffi::c_int;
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
    fn MPI_Send(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Waitall(
        count: ::core::ffi::c_int,
        array_of_requests: *mut MPI_Request,
        array_of_statuses: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn solve_evp_complex_(
        n2: *mut ::core::ffi::c_int,
        MaxN: *mut ::core::ffi::c_int,
        Hs2: *mut dcomplex,
        na_rows2_1: *mut ::core::ffi::c_int,
        a: *mut ::core::ffi::c_double,
        Cs2: *mut dcomplex,
        na_rows2_2: *mut ::core::ffi::c_int,
        nblk2: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
    );
    fn elpa_solve_evp_complex_2stage_double_impl_(
        n2: *mut ::core::ffi::c_int,
        MaxN: *mut ::core::ffi::c_int,
        Hs2: *mut dcomplex,
        na_rows2_1: *mut ::core::ffi::c_int,
        a: *mut ::core::ffi::c_double,
        Cs2: *mut dcomplex,
        na_rows2_2: *mut ::core::ffi::c_int,
        nblk2: *mut ::core::ffi::c_int,
        na_cols2: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
        mpiworld: *mut ::core::ffi::c_int,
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
pub const LAPACK_ABSTOL: ::core::ffi::c_double = 6.0e-15f64;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Eigen_PHH(
    mut MPI_Current_Comm_WD: MPI_Comm,
    mut ac: *mut *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
    mut bcast_flag: ::core::ffi::c_int,
) {
    let mut numprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(MPI_Current_Comm_WD, &raw mut numprocs);
    if n < 20 as ::core::ffi::c_int || n < numprocs {
        EigenBand_lapack(ac, ko, n, n, 1 as ::core::ffi::c_int);
    } else if CGlobals::scf_eigen_lib_flag == 0 as ::core::ffi::c_int
        || n < 100 as ::core::ffi::c_int
    {
        Eigen_Improved_PHH(MPI_Current_Comm_WD, ac, ko, n, EVmax, bcast_flag);
    } else if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int
        || numprocs == 1 as ::core::ffi::c_int
    {
        Eigen_ELPA1_Co(MPI_Current_Comm_WD, ac, ko, n, EVmax, bcast_flag);
    } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
        Eigen_ELPA2_Co(MPI_Current_Comm_WD, ac, ko, n, EVmax, bcast_flag);
    }
}
unsafe extern "C" fn Eigen_ELPA2_Co(
    mut MPI_Current_Comm_WD: MPI_Comm,
    mut ac: *mut *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
    mut bcast_flag: ::core::ffi::c_int,
) {
    let mut na: ::core::ffi::c_int = n;
    let mut nev: ::core::ffi::c_int = EVmax;
    let mut nblk: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    let mut np_rows: ::core::ffi::c_int = 0;
    let mut np_cols: ::core::ffi::c_int = 0;
    let mut na_rows: ::core::ffi::c_int = 0;
    let mut na_cols: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut my_prow: ::core::ffi::c_int = 0;
    let mut my_pcol: ::core::ffi::c_int = 0;
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut my_blacs_ctxt: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut nprow: ::core::ffi::c_int = 0;
    let mut npcol: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut zero: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut one: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut LOCr: ::core::ffi::c_int = 0;
    let mut LOCc: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_int = 0;
    let mut irow: ::core::ffi::c_int = 0;
    let mut icol: ::core::ffi::c_int = 0;
    let mut mpiworld: ::core::ffi::c_int = 0;
    let mut a: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut z: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut lz: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    MPI_Comm_size(MPI_Current_Comm_WD, &raw mut numprocs);
    MPI_Comm_rank(MPI_Current_Comm_WD, &raw mut myid);
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Status;
    mpiworld = MPI_Comm_c2f(MPI_Current_Comm_WD);
    np_cols = sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double) as ::core::ffi::c_int;
    while !(numprocs % np_cols == 0 as ::core::ffi::c_int) {
        np_cols -= 1;
        if !(np_cols >= 2 as ::core::ffi::c_int) {
            break;
        }
    }
    np_rows = numprocs / np_cols;
    my_prow = myid / np_cols;
    my_pcol = myid % np_cols;
    MPI_Comm_split(
        MPI_Current_Comm_WD,
        my_pcol,
        my_prow,
        &raw mut mpi_comm_rows,
    );
    MPI_Comm_split(
        MPI_Current_Comm_WD,
        my_prow,
        my_pcol,
        &raw mut mpi_comm_cols,
    );
    na_rows = numrocC(na, nblk, my_prow, 0 as ::core::ffi::c_int, np_rows);
    na_cols = numrocC(na, nblk, my_pcol, 0 as ::core::ffi::c_int, np_cols);
    a = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(na_rows as size_t)
            .wrapping_mul(na_cols as size_t),
    ) as *mut dcomplex;
    z = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(na_rows as size_t)
            .wrapping_mul(na_cols as size_t),
    ) as *mut dcomplex;
    'port_c_scope_11069: {
        i = 0 as ::core::ffi::c_int;
        while i < na_rows {
            'port_c_scope_11836: {
                'port_c_scope_11837: {
                    j = 0 as ::core::ffi::c_int;
                    while j < na_cols {
                        'port_c_scope_11841: {
                            ig = np_rows * nblk * (i / nblk)
                                + i % nblk
                                + (np_rows + my_prow) % np_rows * nblk
                                + 1 as ::core::ffi::c_int;
                            jg = np_cols * nblk * (j / nblk)
                                + j % nblk
                                + (np_cols + my_pcol) % np_cols * nblk
                                + 1 as ::core::ffi::c_int;
                            (*a.offset((j * na_rows + i) as isize)).r =
                                (*(*ac.offset(ig as isize)).offset(jg as isize)).r;
                            (*a.offset((j * na_rows + i) as isize)).i =
                                (*(*ac.offset(ig as isize)).offset(jg as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
    mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
    elpa_solve_evp_complex_2stage_double_impl_(
        &raw mut na,
        &raw mut nev,
        a,
        &raw mut na_rows,
        ko.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        z,
        &raw mut na_rows,
        &raw mut nblk,
        &raw mut na_cols,
        &raw mut mpi_comm_rows_int,
        &raw mut mpi_comm_cols_int,
        &raw mut mpiworld,
    );
    MPI_Comm_free(&raw mut mpi_comm_rows);
    MPI_Comm_free(&raw mut mpi_comm_cols);
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_11158: {
            'port_c_scope_11267: {
                node = 0 as ::core::ffi::c_int;
                while node < numprocs {
                    'port_c_scope_11271: {
                        if node == 0 as ::core::ffi::c_int {
                            'port_c_scope_11274: {
                                'port_c_scope_11584: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < na_rows {
                                        'port_c_scope_11588: {
                                            'port_c_scope_11589: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < na_cols {
                                                    'port_c_scope_11593: {
                                                        ig = np_rows * nblk * (i / nblk)
                                                            + i % nblk
                                                            + (np_rows + my_prow) % np_rows * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        jg = np_cols * nblk * (j / nblk)
                                                            + j % nblk
                                                            + (np_cols + my_pcol) % np_cols * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .r = (*z
                                                            .offset((j * na_rows + i) as isize))
                                                        .r;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .i = (*z
                                                            .offset((j * na_rows + i) as isize))
                                                        .i;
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
                            'port_c_scope_11275: {
                                MPI_Recv(
                                    &raw mut irow as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    10 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                MPI_Recv(
                                    &raw mut icol as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    20 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                MPI_Recv(
                                    &raw mut LOCr as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    40 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                MPI_Recv(
                                    &raw mut LOCc as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    50 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                lz = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                        .wrapping_mul(LOCr as size_t)
                                        .wrapping_mul(LOCc as size_t),
                                ) as *mut dcomplex;
                                MPI_Recv(
                                    lz as *mut ::core::ffi::c_void,
                                    LOCr * LOCc * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    30 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                'port_c_scope_11282: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < LOCr {
                                        'port_c_scope_11294: {
                                            'port_c_scope_11295: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < LOCc {
                                                    'port_c_scope_11299: {
                                                        ig = np_rows * nblk * (i / nblk)
                                                            + i % nblk
                                                            + (np_rows + irow) % np_rows * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        jg = np_cols * nblk * (j / nblk)
                                                            + j % nblk
                                                            + (np_cols + icol) % np_cols * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .r =
                                                            (*lz.offset((j * LOCr + i) as isize)).r;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .i =
                                                            (*lz.offset((j * LOCr + i) as isize)).i;
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                free(lz as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                    node += 1;
                }
            }
        }
    } else {
        'port_c_scope_11159: {
            MPI_Send(
                &raw mut my_prow as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                &raw mut my_pcol as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                20 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                &raw mut na_rows as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                40 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                &raw mut na_cols as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                50 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                z as *const ::core::ffi::c_void,
                na_rows * na_cols * 2 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                30 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
        }
    }
    'port_c_scope_11076: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_11105: {
                MPI_Bcast(
                    *ac.offset(i as isize) as *mut ::core::ffi::c_void,
                    (nev + 1 as ::core::ffi::c_int) * 2 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    0 as ::core::ffi::c_int,
                    MPI_Current_Comm_WD,
                );
                MPI_Barrier(MPI_Current_Comm_WD);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    free(z as *mut ::core::ffi::c_void);
    free(stat_send as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Eigen_ELPA1_Co(
    mut MPI_Current_Comm_WD: MPI_Comm,
    mut ac: *mut *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
    mut bcast_flag: ::core::ffi::c_int,
) {
    let mut na: ::core::ffi::c_int = n;
    let mut nev: ::core::ffi::c_int = EVmax;
    let mut nblk: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    let mut np_rows: ::core::ffi::c_int = 0;
    let mut np_cols: ::core::ffi::c_int = 0;
    let mut na_rows: ::core::ffi::c_int = 0;
    let mut na_cols: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut my_prow: ::core::ffi::c_int = 0;
    let mut my_pcol: ::core::ffi::c_int = 0;
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut my_blacs_ctxt: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut nprow: ::core::ffi::c_int = 0;
    let mut npcol: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut zero: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut one: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut LOCr: ::core::ffi::c_int = 0;
    let mut LOCc: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_int = 0;
    let mut irow: ::core::ffi::c_int = 0;
    let mut icol: ::core::ffi::c_int = 0;
    let mut mpiworld: ::core::ffi::c_int = 0;
    let mut a: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut z: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut lz: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    MPI_Comm_size(MPI_Current_Comm_WD, &raw mut numprocs);
    MPI_Comm_rank(MPI_Current_Comm_WD, &raw mut myid);
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Status;
    mpiworld = MPI_Comm_c2f(MPI_Current_Comm_WD);
    np_cols = sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double) as ::core::ffi::c_int;
    while !(numprocs % np_cols == 0 as ::core::ffi::c_int) {
        np_cols -= 1;
        if !(np_cols >= 2 as ::core::ffi::c_int) {
            break;
        }
    }
    np_rows = numprocs / np_cols;
    my_prow = myid / np_cols;
    my_pcol = myid % np_cols;
    MPI_Comm_split(
        MPI_Current_Comm_WD,
        my_pcol,
        my_prow,
        &raw mut mpi_comm_rows,
    );
    MPI_Comm_split(
        MPI_Current_Comm_WD,
        my_prow,
        my_pcol,
        &raw mut mpi_comm_cols,
    );
    na_rows = numrocC(na, nblk, my_prow, 0 as ::core::ffi::c_int, np_rows);
    na_cols = numrocC(na, nblk, my_pcol, 0 as ::core::ffi::c_int, np_cols);
    a = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(na_rows as size_t)
            .wrapping_mul(na_cols as size_t),
    ) as *mut dcomplex;
    z = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(na_rows as size_t)
            .wrapping_mul(na_cols as size_t),
    ) as *mut dcomplex;
    'port_c_scope_12304: {
        i = 0 as ::core::ffi::c_int;
        while i < na_rows {
            'port_c_scope_13053: {
                'port_c_scope_13054: {
                    j = 0 as ::core::ffi::c_int;
                    while j < na_cols {
                        'port_c_scope_13058: {
                            ig = np_rows * nblk * (i / nblk)
                                + i % nblk
                                + (np_rows + my_prow) % np_rows * nblk
                                + 1 as ::core::ffi::c_int;
                            jg = np_cols * nblk * (j / nblk)
                                + j % nblk
                                + (np_cols + my_pcol) % np_cols * nblk
                                + 1 as ::core::ffi::c_int;
                            (*a.offset((j * na_rows + i) as isize)).r =
                                (*(*ac.offset(ig as isize)).offset(jg as isize)).r;
                            (*a.offset((j * na_rows + i) as isize)).i =
                                (*(*ac.offset(ig as isize)).offset(jg as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
    mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
    solve_evp_complex_(
        &raw mut na,
        &raw mut nev,
        a,
        &raw mut na_rows,
        ko.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        z,
        &raw mut na_rows,
        &raw mut nblk,
        &raw mut mpi_comm_rows_int,
        &raw mut mpi_comm_cols_int,
    );
    MPI_Comm_free(&raw mut mpi_comm_rows);
    MPI_Comm_free(&raw mut mpi_comm_cols);
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_12387: {
            'port_c_scope_12494: {
                node = 0 as ::core::ffi::c_int;
                while node < numprocs {
                    'port_c_scope_12498: {
                        if node == 0 as ::core::ffi::c_int {
                            'port_c_scope_12501: {
                                'port_c_scope_12809: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < na_rows {
                                        'port_c_scope_12813: {
                                            'port_c_scope_12814: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < na_cols {
                                                    'port_c_scope_12818: {
                                                        ig = np_rows * nblk * (i / nblk)
                                                            + i % nblk
                                                            + (np_rows + my_prow) % np_rows * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        jg = np_cols * nblk * (j / nblk)
                                                            + j % nblk
                                                            + (np_cols + my_pcol) % np_cols * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .r = (*z
                                                            .offset((j * na_rows + i) as isize))
                                                        .r;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .i = (*z
                                                            .offset((j * na_rows + i) as isize))
                                                        .i;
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
                            'port_c_scope_12502: {
                                MPI_Recv(
                                    &raw mut irow as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    10 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                MPI_Recv(
                                    &raw mut icol as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    20 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                MPI_Recv(
                                    &raw mut LOCr as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    40 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                MPI_Recv(
                                    &raw mut LOCc as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    50 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                lz = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                        .wrapping_mul(LOCr as size_t)
                                        .wrapping_mul(LOCc as size_t),
                                ) as *mut dcomplex;
                                MPI_Recv(
                                    lz as *mut ::core::ffi::c_void,
                                    LOCr * LOCc * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    node,
                                    30 as ::core::ffi::c_int,
                                    MPI_Current_Comm_WD,
                                    stat_send,
                                );
                                'port_c_scope_12509: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < LOCr {
                                        'port_c_scope_12521: {
                                            'port_c_scope_12522: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < LOCc {
                                                    'port_c_scope_12526: {
                                                        ig = np_rows * nblk * (i / nblk)
                                                            + i % nblk
                                                            + (np_rows + irow) % np_rows * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        jg = np_cols * nblk * (j / nblk)
                                                            + j % nblk
                                                            + (np_cols + icol) % np_cols * nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .r =
                                                            (*lz.offset((j * LOCr + i) as isize)).r;
                                                        (*(*ac.offset(ig as isize))
                                                            .offset(jg as isize))
                                                        .i =
                                                            (*lz.offset((j * LOCr + i) as isize)).i;
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                free(lz as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                    node += 1;
                }
            }
        }
    } else {
        'port_c_scope_12388: {
            MPI_Send(
                &raw mut my_prow as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                10 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                &raw mut my_pcol as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                20 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                &raw mut na_rows as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                40 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                &raw mut na_cols as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                50 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
            MPI_Send(
                z as *const ::core::ffi::c_void,
                na_rows * na_cols * 2 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                30 as ::core::ffi::c_int,
                MPI_Current_Comm_WD,
            );
        }
    }
    'port_c_scope_12311: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12339: {
                MPI_Bcast(
                    *ac.offset(i as isize) as *mut ::core::ffi::c_void,
                    (nev + 1 as ::core::ffi::c_int) * 2 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    0 as ::core::ffi::c_int,
                    MPI_Current_Comm_WD,
                );
                MPI_Barrier(MPI_Current_Comm_WD);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    free(z as *mut ::core::ffi::c_void);
    free(stat_send as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn numrocC(
    mut N: ::core::ffi::c_int,
    mut NB: ::core::ffi::c_int,
    mut IPROC: ::core::ffi::c_int,
    mut ISRCPROC: ::core::ffi::c_int,
    mut NPROCS: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut EXTRABLKS: ::core::ffi::c_int = 0;
    let mut MYDIST: ::core::ffi::c_int = 0;
    let mut NBLOCKS: ::core::ffi::c_int = 0;
    let mut NUMROC: ::core::ffi::c_int = 0;
    MYDIST = (NPROCS + IPROC - ISRCPROC) % NPROCS;
    NBLOCKS = N / NB;
    NUMROC = NBLOCKS / NPROCS * NB;
    EXTRABLKS = NBLOCKS % NPROCS;
    if MYDIST < EXTRABLKS {
        NUMROC = NUMROC + NB;
    } else if MYDIST == EXTRABLKS {
        NUMROC = NUMROC + N % NB;
    }
    return NUMROC;
}
unsafe extern "C" fn Eigen_Improved_PHH(
    mut MPI_Current_Comm_WD: MPI_Comm,
    mut ac: *mut *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
    mut bcast_flag: ::core::ffi::c_int,
) {
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut ad: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut u: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut b1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut p: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut q: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tmp0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut uu: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alphar: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alphai: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let mut s3: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut ar: ::core::ffi::c_double = 0.;
    let mut ai: ::core::ffi::c_double = 0.;
    let mut br: ::core::ffi::c_double = 0.;
    let mut bi: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut a1: ::core::ffi::c_double = 0.;
    let mut a2: ::core::ffi::c_double = 0.;
    let mut a3: ::core::ffi::c_double = 0.;
    let mut a4: ::core::ffi::c_double = 0.;
    let mut a5: ::core::ffi::c_double = 0.;
    let mut a6: ::core::ffi::c_double = 0.;
    let mut b7: ::core::ffi::c_double = 0.;
    let mut r3: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut xap: ::core::ffi::c_double = 0.;
    let mut my_r: ::core::ffi::c_double = 0.;
    let mut bb: ::core::ffi::c_double = 0.;
    let mut bb1: ::core::ffi::c_double = 0.;
    let mut ui: ::core::ffi::c_double = 0.;
    let mut uj: ::core::ffi::c_double = 0.;
    let mut uij: ::core::ffi::c_double = 0.;
    let mut jj: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ll: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut k0: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut nump: ::core::ffi::c_int = 0;
    let mut jk: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut nn: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut is0: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time1a: ::core::ffi::c_double = 0.;
    let mut time1b: ::core::ffi::c_double = 0.;
    let mut time1c: ::core::ffi::c_double = 0.;
    let mut time1d: ::core::ffi::c_double = 0.;
    let mut time1e: ::core::ffi::c_double = 0.;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut row_flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut a1d: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    MPI_Comm_size(MPI_Current_Comm_WD, &raw mut numprocs);
    MPI_Comm_rank(MPI_Current_Comm_WD, &raw mut myid);
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    if numprocs <= EVmax {
        'port_c_scope_19128: {
            av_num = EVmax as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_19197: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_19219: {
                        *is1.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is1.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie1.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = EVmax;
        }
    } else {
        'port_c_scope_19129: {
            'port_c_scope_19130: {
                ID = 0 as ::core::ffi::c_int;
                while ID < EVmax {
                    'port_c_scope_19165: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_19131: {
                ID = EVmax;
                while ID < numprocs {
                    'port_c_scope_19135: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    n2 = n + 5 as ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    row_flag =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n2 as size_t))
            as *mut ::core::ffi::c_int;
    ad = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_13434: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_19052: {
                let fresh0 = &raw mut *ad.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    b1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    u = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    uu = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    p = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n2 as size_t),
    ) as *mut dcomplex;
    q = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    a1d = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t)
            .wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    alphar = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    alphai = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_13443: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 2 as ::core::ffi::c_int {
            'port_c_scope_18917: {
                *uu.offset(i as isize) = 0.0f64;
                *b1.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        printf(
            b"size n=%3d EVmax=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
            n,
            EVmax,
        );
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    time1 = 0.0f64;
    time2 = 0.0f64;
    time1a = 0.0f64;
    time1b = 0.0f64;
    time1c = 0.0f64;
    time1d = 0.0f64;
    time1e = 0.0f64;
    if numprocs <= n - 1 as ::core::ffi::c_int {
        'port_c_scope_18706: {
            av_num = (n - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                / numprocs as ::core::ffi::c_double;
            'port_c_scope_18780: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18802: {
                        *is2.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 2 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is2.offset(0 as ::core::ffi::c_int as isize) = 2 as ::core::ffi::c_int;
            *ie2.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = n;
        }
    } else {
        'port_c_scope_18707: {
            'port_c_scope_18708: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n - 1 as ::core::ffi::c_int {
                    'port_c_scope_18745: {
                        *is2.offset(ID as isize) = ID + 2 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 2 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_18709: {
                ID = n - 1 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18713: {
                        *is2.offset(ID as isize) = 2 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    *row_flag.offset(1 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_13455: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_18659: {
                'port_c_scope_18660: {
                    i = *is2.offset(ID as isize);
                    while i <= *ie2.offset(ID as isize) {
                        'port_c_scope_18664: {
                            *row_flag.offset(i as isize) = ID;
                        }
                        i += 1;
                    }
                }
            }
            ID += 1;
        }
    }
    'port_c_scope_13456: {
        i = 1 as ::core::ffi::c_int;
        while i <= n - 1 as ::core::ffi::c_int {
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            s2 = 0.0f64;
            (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r =
                (*(*ac.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).r;
            (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i =
                -(*(*ac.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).i;
            'port_c_scope_16098: {
                i1 = i + 2 as ::core::ffi::c_int;
                while i1 <= n - 1 as ::core::ffi::c_int {
                    'port_c_scope_18396: {
                        (*u.offset((i1 + 0 as ::core::ffi::c_int) as isize)).r = (*(*ac
                            .offset(i as isize))
                        .offset((i1 + 0 as ::core::ffi::c_int) as isize))
                        .r;
                        (*u.offset((i1 + 0 as ::core::ffi::c_int) as isize)).i = -(*(*ac
                            .offset(i as isize))
                        .offset((i1 + 0 as ::core::ffi::c_int) as isize))
                        .i;
                        (*u.offset((i1 + 1 as ::core::ffi::c_int) as isize)).r = (*(*ac
                            .offset(i as isize))
                        .offset((i1 + 1 as ::core::ffi::c_int) as isize))
                        .r;
                        (*u.offset((i1 + 1 as ::core::ffi::c_int) as isize)).i = -(*(*ac
                            .offset(i as isize))
                        .offset((i1 + 1 as ::core::ffi::c_int) as isize))
                        .i;
                        s2 += (*u.offset((i1 + 0 as ::core::ffi::c_int) as isize)).r
                            * (*u.offset((i1 + 0 as ::core::ffi::c_int) as isize)).r
                            + (*u.offset((i1 + 0 as ::core::ffi::c_int) as isize)).i
                                * (*u.offset((i1 + 0 as ::core::ffi::c_int) as isize)).i
                            + (*u.offset((i1 + 1 as ::core::ffi::c_int) as isize)).r
                                * (*u.offset((i1 + 1 as ::core::ffi::c_int) as isize)).r
                            + (*u.offset((i1 + 1 as ::core::ffi::c_int) as isize)).i
                                * (*u.offset((i1 + 1 as ::core::ffi::c_int) as isize)).i;
                    }
                    i1 += 2 as ::core::ffi::c_int;
                }
            }
            i1s = n + 1 as ::core::ffi::c_int
                - (n + 1 as ::core::ffi::c_int - (i + 2 as ::core::ffi::c_int))
                    % 2 as ::core::ffi::c_int;
            'port_c_scope_16100: {
                i1 = i1s;
                while i + 2 as ::core::ffi::c_int <= i1 && i1 <= n {
                    'port_c_scope_18279: {
                        (*u.offset(i1 as isize)).r =
                            (*(*ac.offset(i as isize)).offset(i1 as isize)).r;
                        (*u.offset(i1 as isize)).i =
                            -(*(*ac.offset(i as isize)).offset(i1 as isize)).i;
                        s2 += (*u.offset(i1 as isize)).r * (*u.offset(i1 as isize)).r
                            + (*u.offset(i1 as isize)).i * (*u.offset(i1 as isize)).i;
                    }
                    i1 += 1;
                }
            }
            (*u.offset(i as isize)).r = s2;
            ID = *row_flag.offset(i as isize);
            count = n - i + 1 as ::core::ffi::c_int;
            if myid == ID {
                'port_c_scope_17992: {
                    i2 = 2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int;
                    'port_c_scope_18097: {
                        i1 = i;
                        while i1 <= n {
                            'port_c_scope_18194: {
                                *a1d.offset(i2 as isize) = (*u.offset(i1 as isize)).r;
                                i2 += 1;
                                *a1d.offset(i2 as isize) = (*u.offset(i1 as isize)).i;
                                i2 += 1;
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_18098: {
                        IDS = ID + 1 as ::core::ffi::c_int;
                        while IDS < numprocs {
                            'port_c_scope_18135: {
                                MPI_Isend(
                                    a1d.offset(
                                        (2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int)
                                            as isize,
                                    )
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    2 as ::core::ffi::c_int * count,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    MPI_Current_Comm_WD,
                                    request_send
                                        .offset((IDS - (ID + 1 as ::core::ffi::c_int)) as isize)
                                        as *mut MPI_Request,
                                );
                            }
                            IDS += 1;
                        }
                    }
                    num = numprocs - 1 as ::core::ffi::c_int - (ID + 1 as ::core::ffi::c_int)
                        + 1 as ::core::ffi::c_int;
                    if 1 as ::core::ffi::c_int <= num {
                        'port_c_scope_18102: {
                            MPI_Waitall(num, request_send as *mut MPI_Request, stat_send);
                        }
                    }
                }
            } else if ID + 1 as ::core::ffi::c_int <= myid {
                'port_c_scope_17995: {
                    MPI_Recv(
                        a1d.offset((2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int) as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        2 as ::core::ffi::c_int * count,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        ID,
                        tag,
                        MPI_Current_Comm_WD,
                        &raw mut stat,
                    );
                    i2 = 2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int;
                    'port_c_scope_17998: {
                        i1 = i;
                        while i1 <= n {
                            'port_c_scope_18002: {
                                (*u.offset(i1 as isize)).r = *a1d.offset(i2 as isize);
                                i2 += 1;
                                (*u.offset(i1 as isize)).i = *a1d.offset(i2 as isize);
                                i2 += 1;
                            }
                            i1 += 1;
                        }
                    }
                }
            }
            s2 = (*u.offset(i as isize)).r;
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_17965: {
                    dtime(&raw mut Etime1);
                    time1a += Etime1 - Stime1;
                }
            }
            s1 = (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r
                * (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r
                + (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i
                    * (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i;
            s3 = fabs(s1 + s2);
            if ABSTOL
                < fabs((*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r)
                    + fabs((*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i)
            {
                'port_c_scope_17845: {
                    if (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r < 0.0f64 {
                        s3 = sqrt(s3);
                    } else {
                        s3 = -sqrt(s3);
                    }
                }
            } else {
                'port_c_scope_17846: {
                    s3 = sqrt(s3);
                }
            }
            if ABSTOL < fabs(s2)
                || 1.0e-10f64 < fabs((*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i)
                || i == n - 1 as ::core::ffi::c_int
            {
                if measure_time == 1 as ::core::ffi::c_int {
                    dtime(&raw mut Stime1);
                }
                ss.r = (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r;
                ss.i = (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i;
                (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r = s3;
                (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i =
                    0.0f64;
                (*(*ac.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).r = s3;
                (*(*ac.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).i =
                    0.0f64;
                (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r =
                    (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r - s3;
                (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i =
                    (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i;
                u1.r = s3 * s3 - ss.r * s3;
                u1.i = -ss.i * s3;
                u2.r = 2.0f64 * u1.r;
                u2.i = 2.0f64 * u1.i;
                e = u2.r / (u1.r * u1.r + u1.i * u1.i);
                ar = e * u1.r;
                ai = e * u1.i;
                *alphar.offset(i as isize) = ar;
                *alphai.offset(i as isize) = ai;
                *uu.offset(i as isize) = u2.r;
                (*b1.offset(i as isize)).r = ss.r - s3;
                (*b1.offset(i as isize)).i = ss.i;
                my_r = 0.0f64;
                ID0 = *row_flag.offset((i + 1 as ::core::ffi::c_int) as isize);
                if i + 1 as ::core::ffi::c_int <= *is2.offset(myid as isize)
                    || i + 1 as ::core::ffi::c_int <= *ie2.offset(myid as isize)
                {
                    'port_c_scope_17231: {
                        if *is2.offset(myid as isize) < i + 1 as ::core::ffi::c_int {
                            is0 = i + 1 as ::core::ffi::c_int;
                        } else {
                            is0 = *is2.offset(myid as isize);
                        }
                        'port_c_scope_17233: {
                            i1 = is0;
                            while i1 <= *ie2.offset(myid as isize) {
                                'port_c_scope_17261: {
                                    i2 = i1 + (myid - ID0);
                                    (*p.offset(i2 as isize)).r = 0.0f64;
                                    (*p.offset(i2 as isize)).i = 0.0f64;
                                    'port_c_scope_17265: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_17342: {
                                                (*p.offset(i2 as isize)).r +=
                                                    (*(*ac.offset(i1 as isize)).offset(j as isize))
                                                        .r
                                                        * (*u.offset(j as isize)).r
                                                        - (*(*ac.offset(i1 as isize))
                                                            .offset(j as isize))
                                                        .i * (*u.offset(j as isize)).i;
                                                (*p.offset(i2 as isize)).i +=
                                                    (*(*ac.offset(i1 as isize)).offset(j as isize))
                                                        .r
                                                        * (*u.offset(j as isize)).i
                                                        + (*(*ac.offset(i1 as isize))
                                                            .offset(j as isize))
                                                        .i * (*u.offset(j as isize)).r;
                                            }
                                            j += 1;
                                        }
                                    }
                                    (*p.offset(i2 as isize)).r = (*p.offset(i2 as isize)).r / u1.r;
                                    (*p.offset(i2 as isize)).i = (*p.offset(i2 as isize)).i / u1.r;
                                    my_r += (*u.offset(i1 as isize)).r * (*p.offset(i2 as isize)).r
                                        + (*u.offset(i1 as isize)).i * (*p.offset(i2 as isize)).i;
                                }
                                i1 += 1;
                            }
                        }
                        (*p.offset(
                            (*ie2.offset(myid as isize) + (myid - ID0) + 1 as ::core::ffi::c_int)
                                as isize,
                        ))
                        .r = my_r;
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    'port_c_scope_17213: {
                        dtime(&raw mut Etime1);
                        time1b += Etime1 - Stime1;
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    dtime(&raw mut Stime1);
                }
                if ID0 <= myid {
                    'port_c_scope_16758: {
                        nump = numprocs - ID0;
                        num0 = *ie2.offset(myid as isize) - *is2.offset(myid as isize)
                            + 2 as ::core::ffi::c_int;
                        k0 = *is2.offset(myid as isize) + (myid - ID0);
                        i2 = 2 as ::core::ffi::c_int * k0 - 1 as ::core::ffi::c_int;
                        'port_c_scope_16763: {
                            i1 = k0;
                            while i1 <= num0 + k0 - 1 as ::core::ffi::c_int {
                                'port_c_scope_17102: {
                                    *a1d.offset(i2 as isize) = (*p.offset(i1 as isize)).r;
                                    i2 += 1;
                                    *a1d.offset(i2 as isize) = (*p.offset(i1 as isize)).i;
                                    i2 += 1;
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_16764: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < nump {
                                IDS = (myid + ID) % nump + ID0;
                                if !(IDS == myid) {
                                    MPI_Isend(
                                        a1d.offset(
                                            (2 as ::core::ffi::c_int * k0 - 1 as ::core::ffi::c_int)
                                                as isize,
                                        )
                                            as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        2 as ::core::ffi::c_int * num0,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDS,
                                        tag,
                                        MPI_Current_Comm_WD,
                                        request_send.offset((IDS - ID0) as isize)
                                            as *mut MPI_Request,
                                    );
                                }
                                ID += 1;
                            }
                        }
                        'port_c_scope_16765: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < nump {
                                IDR = (myid - ID + nump) % nump + ID0;
                                if !(IDR == myid) {
                                    num1 = *ie2.offset(IDR as isize) - *is2.offset(IDR as isize)
                                        + 2 as ::core::ffi::c_int;
                                    k1 = *is2.offset(IDR as isize) + (IDR - ID0);
                                    MPI_Irecv(
                                        a1d.offset(
                                            (2 as ::core::ffi::c_int * k1 - 1 as ::core::ffi::c_int)
                                                as isize,
                                        )
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        2 as ::core::ffi::c_int * num1,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        tag,
                                        MPI_Current_Comm_WD,
                                        request_recv.offset((IDR - ID0) as isize)
                                            as *mut MPI_Request,
                                    );
                                }
                                ID += 1;
                            }
                        }
                        let fresh1 = &raw mut *request_send.offset((myid - ID0) as isize);
                        *fresh1 = &raw mut CGlobals::ompi_request_null as *mut ::core::ffi::c_void
                            as MPI_Request;
                        let fresh2 = &raw mut *request_recv.offset((myid - ID0) as isize);
                        *fresh2 = &raw mut CGlobals::ompi_request_null as *mut ::core::ffi::c_void
                            as MPI_Request;
                        MPI_Waitall(nump, request_recv as *mut MPI_Request, stat_send);
                        MPI_Waitall(nump, request_send as *mut MPI_Request, stat_send);
                        i2 = 2 as ::core::ffi::c_int * *is2.offset(ID0 as isize)
                            - 1 as ::core::ffi::c_int;
                        'port_c_scope_16771: {
                            i1 = *is2.offset(ID0 as isize);
                            while i1
                                <= *ie2.offset((numprocs - 1 as ::core::ffi::c_int) as isize)
                                    + (numprocs - ID0)
                            {
                                'port_c_scope_16775: {
                                    (*p.offset(i1 as isize)).r = *a1d.offset(i2 as isize);
                                    i2 += 1;
                                    (*p.offset(i1 as isize)).i = *a1d.offset(i2 as isize);
                                    i2 += 1;
                                }
                                i1 += 1;
                            }
                        }
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    'port_c_scope_16740: {
                        dtime(&raw mut Etime1);
                        time1c += Etime1 - Stime1;
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    dtime(&raw mut Stime1);
                }
                r = 0.0f64;
                'port_c_scope_16143: {
                    ID = ID0;
                    while ID < numprocs {
                        'port_c_scope_16694: {
                            r += (*p.offset(
                                (*ie2.offset(ID as isize) + (ID - ID0) + 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                        }
                        ID += 1;
                    }
                }
                'port_c_scope_16144: {
                    ID = ID0 + 1 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_16630: {
                            ID1 = ID - ID0;
                            'port_c_scope_16632: {
                                i1 = *is2.offset(ID as isize);
                                while i1 <= *ie2.offset(ID as isize) {
                                    'port_c_scope_16636: {
                                        *p.offset(i1 as isize) = *p.offset((i1 + ID1) as isize);
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        ID += 1;
                    }
                }
                if i + 1 as ::core::ffi::c_int <= *is2.offset(myid as isize)
                    || i + 1 as ::core::ffi::c_int <= *ie2.offset(myid as isize)
                {
                    'port_c_scope_16436: {
                        r = 0.5f64 * r / u2.r;
                        br = ar * r;
                        bi = -ai * r;
                        'port_c_scope_16440: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_16444: {
                                    tmp1.r = 0.5f64
                                        * ((*p.offset(i1 as isize)).r
                                            - (br * (*u.offset(i1 as isize)).r
                                                - bi * (*u.offset(i1 as isize)).i));
                                    tmp1.i = 0.5f64
                                        * ((*p.offset(i1 as isize)).i
                                            - (br * (*u.offset(i1 as isize)).i
                                                + bi * (*u.offset(i1 as isize)).r));
                                    (*q.offset(i1 as isize)).r = ar * tmp1.r - ai * tmp1.i;
                                    (*q.offset(i1 as isize)).i = ar * tmp1.i + ai * tmp1.r;
                                }
                                i1 += 1;
                            }
                        }
                    }
                }
                if i + 1 as ::core::ffi::c_int <= *is2.offset(myid as isize)
                    || i + 1 as ::core::ffi::c_int <= *ie2.offset(myid as isize)
                {
                    'port_c_scope_16180: {
                        if *is2.offset(myid as isize) < i + 1 as ::core::ffi::c_int {
                            is0 = i + 1 as ::core::ffi::c_int;
                        } else {
                            is0 = *is2.offset(myid as isize);
                        }
                        'port_c_scope_16182: {
                            i1 = is0;
                            while i1 <= *ie2.offset(myid as isize) {
                                'port_c_scope_16186: {
                                    tmp1.r = (*u.offset(i1 as isize)).r;
                                    tmp1.i = (*u.offset(i1 as isize)).i;
                                    tmp2.r = (*q.offset(i1 as isize)).r;
                                    tmp2.i = (*q.offset(i1 as isize)).i;
                                    'port_c_scope_16191: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_16195: {
                                                (*(*ac.offset(i1 as isize)).offset(j1 as isize))
                                                    .r -= tmp1.r * (*q.offset(j1 as isize)).r
                                                    + tmp1.i * (*q.offset(j1 as isize)).i
                                                    + tmp2.r * (*u.offset(j1 as isize)).r
                                                    + tmp2.i * (*u.offset(j1 as isize)).i;
                                                (*(*ac.offset(i1 as isize)).offset(j1 as isize))
                                                    .i -= -tmp1.r * (*q.offset(j1 as isize)).i
                                                    + tmp1.i * (*q.offset(j1 as isize)).r
                                                    - tmp2.r * (*u.offset(j1 as isize)).i
                                                    + tmp2.i * (*u.offset(j1 as isize)).r;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    'port_c_scope_16162: {
                        dtime(&raw mut Etime1);
                        time1d += Etime1 - Stime1;
                    }
                }
                if myid < *row_flag.offset((i + 1 as ::core::ffi::c_int) as isize) {
                    break;
                }
            }
            i += 1;
        }
    }
    MPI_Barrier(MPI_Current_Comm_WD);
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    MPI_Bcast(
        uu.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        n + 1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        numprocs - 1 as ::core::ffi::c_int,
        MPI_Current_Comm_WD,
    );
    i1 = 0 as ::core::ffi::c_int;
    'port_c_scope_13461: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_16004: {
                *a1d.offset(i1 as isize) = (*b1.offset(i as isize)).r;
                i1 += 1;
                *a1d.offset(i1 as isize) = (*b1.offset(i as isize)).i;
                i1 += 1;
            }
            i += 1;
        }
    }
    'port_c_scope_13462: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15960: {
                *a1d.offset(i1 as isize) = *alphar.offset(i as isize);
                i1 += 1;
                *a1d.offset(i1 as isize) = *alphai.offset(i as isize);
                i1 += 1;
            }
            i += 1;
        }
    }
    MPI_Bcast(
        a1d.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        4 as ::core::ffi::c_int * n,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        numprocs - 1 as ::core::ffi::c_int,
        MPI_Current_Comm_WD,
    );
    i1 = 0 as ::core::ffi::c_int;
    'port_c_scope_13465: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15885: {
                (*b1.offset(i as isize)).r = *a1d.offset(i1 as isize);
                i1 += 1;
                (*b1.offset(i as isize)).i = *a1d.offset(i1 as isize);
                i1 += 1;
            }
            i += 1;
        }
    }
    'port_c_scope_13466: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15840: {
                *alphar.offset(i as isize) = *a1d.offset(i1 as isize);
                i1 += 1;
                *alphai.offset(i as isize) = *a1d.offset(i1 as isize);
                i1 += 1;
            }
            i += 1;
        }
    }
    BroadCast_ComplexMatrix(
        MPI_Current_Comm_WD,
        ac,
        n,
        is2,
        ie2,
        myid,
        numprocs,
        stat_send,
        request_send,
        request_recv,
    );
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_15795: {
            dtime(&raw mut Etime1);
            time1e += Etime1 - Stime1;
        }
    }
    'port_c_scope_13469: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15726: {
                'port_c_scope_15727: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_15731: {
                            (*(*ad.offset(i as isize)).offset(j as isize)).r =
                                (*(*ac.offset(i as isize)).offset(j as isize)).r;
                            (*(*ad.offset(i as isize)).offset(j as isize)).i =
                                (*(*ac.offset(i as isize)).offset(j as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_15664: {
            printf(
                b"T0  myid=%2d time1a=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1a,
            );
            printf(
                b"T0  myid=%2d time1b=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1b,
            );
            printf(
                b"T0  myid=%2d time1c=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1c,
            );
            printf(
                b"T0  myid=%2d time1d=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1d,
            );
            printf(
                b"T0  myid=%2d time1e=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1e,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_15641: {
            dtime(&raw mut Etime);
            printf(
                b"T1 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_13473: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15577: {
                *a1d.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    (*(*ad.offset(i as isize)).offset(i as isize)).r;
                *a1d.offset((i - 1 as ::core::ffi::c_int + n) as isize) =
                    (*(*ad.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).r;
            }
            i += 1;
        }
    }
    if CGlobals::dste_flag == 0 as ::core::ffi::c_int {
        lapack_dstegr2(
            n as INTEGER,
            EVmax as INTEGER,
            a1d.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
            a1d.offset(n as isize) as *mut ::core::ffi::c_double,
            ko,
            ac,
        );
    } else if CGlobals::dste_flag == 1 as ::core::ffi::c_int {
        lapack_dstedc2(
            n as INTEGER,
            a1d.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
            a1d.offset(n as isize) as *mut ::core::ffi::c_double,
            ko,
            ac,
        );
    } else if CGlobals::dste_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_15368: {
            if *is1.offset(myid as isize) <= *ie1.offset(myid as isize) {
                'port_c_scope_15371: {
                    lapack_dstevx5(
                        n as INTEGER,
                        *is1.offset(myid as isize) as INTEGER,
                        *ie1.offset(myid as isize) as INTEGER,
                        a1d.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
                        a1d.offset(n as isize) as *mut ::core::ffi::c_double,
                        ko,
                        ac,
                        1 as ::core::ffi::c_int,
                    );
                    'port_c_scope_15373: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs {
                            'port_c_scope_15377: {
                                num1 = *ie1.offset(ID as isize) - *is1.offset(ID as isize)
                                    + 1 as ::core::ffi::c_int;
                                i = *is1.offset(ID as isize);
                                if (0 as ::core::ffi::c_int) < num1 {
                                    'port_c_scope_15382: {
                                        MPI_Bcast(
                                            ko.offset(i as isize) as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            num1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID,
                                            MPI_Current_Comm_WD,
                                        );
                                    }
                                }
                            }
                            ID += 1;
                        }
                    }
                }
            }
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_15339: {
            dtime(&raw mut Etime);
            printf(
                b"T2 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_13477: {
        i = 2 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15227: {
                (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i =
                    -(*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
                (*(*ad.offset(i as isize)).offset((i - 1 as ::core::ffi::c_int) as isize)).r =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                (*(*ad.offset(i as isize)).offset((i - 1 as ::core::ffi::c_int) as isize)).i =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
            }
            i += 1;
        }
    }
    'port_c_scope_13478: {
        k = *is1.offset(myid as isize);
        while k <= *ie1.offset(myid as isize) - 1 as ::core::ffi::c_int {
            'port_c_scope_14488: {
                'port_c_scope_14489: {
                    nn = 1 as ::core::ffi::c_int;
                    while nn <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_14493: {
                            if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                'port_c_scope_14496: {
                                    tmp0.r = 0.0f64;
                                    tmp0.i = 0.0f64;
                                    tmp1.r = 0.0f64;
                                    tmp1.i = 0.0f64;
                                    'port_c_scope_14501: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_14901: {
                                                tmp0.r += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(
                                                    (k + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .r - (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(
                                                    (k + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .i;
                                                tmp0.i += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(
                                                    (k + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .r + (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(
                                                    (k + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .i;
                                                tmp1.r += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(
                                                    (k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .r - (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(
                                                    (k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .i;
                                                tmp1.i += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(
                                                    (k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .r + (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(
                                                    (k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .i;
                                            }
                                            i += 1;
                                        }
                                    }
                                    ss0.r = (*alphar.offset((n - nn) as isize) * tmp0.r
                                        - *alphai.offset((n - nn) as isize) * tmp0.i)
                                        / *uu.offset((n - nn) as isize);
                                    ss0.i = (*alphar.offset((n - nn) as isize) * tmp0.i
                                        + *alphai.offset((n - nn) as isize) * tmp0.r)
                                        / *uu.offset((n - nn) as isize);
                                    ss1.r = (*alphar.offset((n - nn) as isize) * tmp1.r
                                        - *alphai.offset((n - nn) as isize) * tmp1.i)
                                        / *uu.offset((n - nn) as isize);
                                    ss1.i = (*alphar.offset((n - nn) as isize) * tmp1.i
                                        + *alphai.offset((n - nn) as isize) * tmp1.r)
                                        / *uu.offset((n - nn) as isize);
                                    'port_c_scope_14506: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_14510: {
                                                (*(*ac.offset(
                                                    (k + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .r -= ss0.r
                                                    * (*(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                    .r
                                                    + ss0.i
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i;
                                                (*(*ac.offset(
                                                    (k + 0 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .i -= -ss0.r
                                                    * (*(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                    .i
                                                    + ss0.i
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .r;
                                                (*(*ac.offset(
                                                    (k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .r -= ss1.r
                                                    * (*(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                    .r
                                                    + ss1.i
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i;
                                                (*(*ac.offset(
                                                    (k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(i as isize))
                                                .i -= -ss1.r
                                                    * (*(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                    .i
                                                    + ss1.i
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .r;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        nn += 1;
                    }
                }
            }
            k += 2 as ::core::ffi::c_int;
        }
    }
    ks = *ie1.offset(myid as isize) + 1 as ::core::ffi::c_int
        - (*ie1.offset(myid as isize) + 1 as ::core::ffi::c_int - *is1.offset(myid as isize))
            % 2 as ::core::ffi::c_int;
    'port_c_scope_13480: {
        k = ks;
        while *is1.offset(myid as isize) <= k && k <= *ie1.offset(myid as isize) {
            'port_c_scope_14044: {
                'port_c_scope_14045: {
                    nn = 1 as ::core::ffi::c_int;
                    while nn <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_14049: {
                            if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                'port_c_scope_14052: {
                                    tmp1.r = 0.0f64;
                                    tmp1.i = 0.0f64;
                                    'port_c_scope_14055: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_14264: {
                                                tmp1.r += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .r - (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .i;
                                                tmp1.i += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .r + (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .i;
                                            }
                                            i += 1;
                                        }
                                    }
                                    ss.r = (*alphar.offset((n - nn) as isize) * tmp1.r
                                        - *alphai.offset((n - nn) as isize) * tmp1.i)
                                        / *uu.offset((n - nn) as isize);
                                    ss.i = (*alphar.offset((n - nn) as isize) * tmp1.i
                                        + *alphai.offset((n - nn) as isize) * tmp1.r)
                                        / *uu.offset((n - nn) as isize);
                                    'port_c_scope_14058: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_14062: {
                                                (*(*ac.offset(k as isize)).offset(i as isize)).r -=
                                                    ss.r * (*(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                    .r + ss.i
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i;
                                                (*(*ac.offset(k as isize)).offset(i as isize)).i -=
                                                    -ss.r
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i
                                                        + ss.i
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        nn += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_14019: {
            dtime(&raw mut Etime);
            printf(
                b"T3 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_13483: {
        j = *is1.offset(myid as isize);
        while j <= *ie1.offset(myid as isize) {
            'port_c_scope_13848: {
                sum = 0.0f64;
                'port_c_scope_13850: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_13930: {
                            sum += (*(*ac.offset(j as isize)).offset(i as isize)).r
                                * (*(*ac.offset(j as isize)).offset(i as isize)).r
                                + (*(*ac.offset(j as isize)).offset(i as isize)).i
                                    * (*(*ac.offset(j as isize)).offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                sum = 1.0f64 / sqrt(sum);
                'port_c_scope_13852: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_13856: {
                            (*(*ac.offset(j as isize)).offset(i as isize)).r =
                                (*(*ac.offset(j as isize)).offset(i as isize)).r * sum;
                            (*(*ac.offset(j as isize)).offset(i as isize)).i =
                                (*(*ac.offset(j as isize)).offset(i as isize)).i * sum;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_13823: {
            dtime(&raw mut Etime);
            printf(
                b"T4 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime - Stime,
            );
        }
    }
    if bcast_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_13734: {
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime);
            }
            BroadCast_ComplexMatrix(
                MPI_Current_Comm_WD,
                ac,
                n,
                is1,
                ie1,
                myid,
                numprocs,
                stat_send,
                request_send,
                request_recv,
            );
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_13739: {
                    dtime(&raw mut Etime);
                    printf(
                        b"T5 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        myid,
                        Etime - Stime,
                    );
                }
            }
        }
    }
    'port_c_scope_13486: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_13652: {
                'port_c_scope_13653: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_13657: {
                            tmp1 = *(*ac.offset(i as isize)).offset(j as isize);
                            tmp2 = *(*ac.offset(j as isize)).offset(i as isize);
                            *(*ac.offset(i as isize)).offset(j as isize) = tmp2;
                            *(*ac.offset(j as isize)).offset(i as isize) = tmp1;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(row_flag as *mut ::core::ffi::c_void);
    'port_c_scope_13495: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_13571: {
                free(*ad.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ad as *mut ::core::ffi::c_void);
    free(b1 as *mut ::core::ffi::c_void);
    free(u as *mut ::core::ffi::c_void);
    free(uu as *mut ::core::ffi::c_void);
    free(p as *mut ::core::ffi::c_void);
    free(q as *mut ::core::ffi::c_void);
    free(a1d as *mut ::core::ffi::c_void);
    free(alphar as *mut ::core::ffi::c_void);
    free(alphai as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Eigen_Original_PHH(
    mut MPI_Current_Comm_WD: MPI_Comm,
    mut ac: *mut *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
    mut bcast_flag: ::core::ffi::c_int,
) {
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut ad: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut u: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut b1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut p: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut q: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss: dcomplex = dcomplex { r: 0., i: 0. };
    let mut D: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut E: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut uu: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alphar: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alphai: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let mut s3: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut ar: ::core::ffi::c_double = 0.;
    let mut ai: ::core::ffi::c_double = 0.;
    let mut br: ::core::ffi::c_double = 0.;
    let mut bi: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut a1: ::core::ffi::c_double = 0.;
    let mut a2: ::core::ffi::c_double = 0.;
    let mut a3: ::core::ffi::c_double = 0.;
    let mut a4: ::core::ffi::c_double = 0.;
    let mut a5: ::core::ffi::c_double = 0.;
    let mut a6: ::core::ffi::c_double = 0.;
    let mut b7: ::core::ffi::c_double = 0.;
    let mut r1: ::core::ffi::c_double = 0.;
    let mut r2: ::core::ffi::c_double = 0.;
    let mut r3: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut xap: ::core::ffi::c_double = 0.;
    let mut bb: ::core::ffi::c_double = 0.;
    let mut bb1: ::core::ffi::c_double = 0.;
    let mut ui: ::core::ffi::c_double = 0.;
    let mut uj: ::core::ffi::c_double = 0.;
    let mut uij: ::core::ffi::c_double = 0.;
    let mut jj: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ll: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut jk: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut nn: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time1a: ::core::ffi::c_double = 0.;
    let mut time1b: ::core::ffi::c_double = 0.;
    let mut time1c: ::core::ffi::c_double = 0.;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    MPI_Comm_size(MPI_Current_Comm_WD, &raw mut numprocs);
    MPI_Comm_rank(MPI_Current_Comm_WD, &raw mut myid);
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    if numprocs <= EVmax {
        'port_c_scope_23159: {
            av_num = EVmax as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_23229: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_23251: {
                        *is1.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is1.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie1.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = EVmax;
        }
    } else {
        'port_c_scope_23160: {
            'port_c_scope_23161: {
                ID = 0 as ::core::ffi::c_int;
                while ID < EVmax {
                    'port_c_scope_23197: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_23162: {
                ID = EVmax;
                while ID < numprocs {
                    'port_c_scope_23166: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    n2 = n + 5 as ::core::ffi::c_int;
    ad = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_20344: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_23094: {
                let fresh3 = &raw mut *ad.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    b1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    u = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    uu = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    p = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    q = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    D = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    E = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    alphar = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    alphai = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_20354: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 2 as ::core::ffi::c_int {
            'port_c_scope_22972: {
                *uu.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        printf(
            b"size n=%3d EVmax=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
            n,
            EVmax,
        );
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    time1 = 0.0f64;
    time2 = 0.0f64;
    time1a = 0.0f64;
    time1b = 0.0f64;
    time1c = 0.0f64;
    'port_c_scope_20362: {
        i = 1 as ::core::ffi::c_int;
        while i <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_21712: {
                s1 = (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r
                    * (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r
                    + (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i
                        * (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .i;
                s2 = 0.0f64;
                (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r =
                    (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r;
                (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i =
                    (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i;
                'port_c_scope_21717: {
                    i1 = i + 2 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_22735: {
                            tmp1.r = (*(*ac.offset(i1 as isize)).offset(i as isize)).r;
                            tmp1.i = (*(*ac.offset(i1 as isize)).offset(i as isize)).i;
                            s2 += tmp1.r * tmp1.r + tmp1.i * tmp1.i;
                            (*u.offset(i1 as isize)).r = tmp1.r;
                            (*u.offset(i1 as isize)).i = tmp1.i;
                        }
                        i1 += 1;
                    }
                }
                s3 = fabs(s1 + s2);
                if ABSTOL
                    < fabs(
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize))
                            .r,
                    ) + fabs(
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize))
                            .i,
                    )
                {
                    'port_c_scope_22642: {
                        if (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .r < 0.0f64
                        {
                            s3 = sqrt(s3);
                        } else {
                            s3 = -sqrt(s3);
                        }
                    }
                } else {
                    'port_c_scope_22643: {
                        s3 = sqrt(s3);
                    }
                }
                if ABSTOL < fabs(s2) || i == n - 1 as ::core::ffi::c_int {
                    'port_c_scope_21722: {
                        ss.r = (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .r;
                        ss.i = (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .i;
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .r = s3;
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .i = 0.0f64;
                        (*(*ac.offset(i as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                        .r = s3;
                        (*(*ac.offset(i as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                        .i = 0.0f64;
                        (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r =
                            (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r - s3;
                        (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i =
                            (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i;
                        u1.r = s3 * s3 - ss.r * s3;
                        u1.i = -ss.i * s3;
                        u2.r = 2.0f64 * u1.r;
                        u2.i = 2.0f64 * u1.i;
                        e = u2.r / (u1.r * u1.r + u1.i * u1.i);
                        ar = e * u1.r;
                        ai = e * u1.i;
                        *alphar.offset(i as isize) = ar;
                        *alphai.offset(i as isize) = ai;
                        *uu.offset(i as isize) = u2.r;
                        (*b1.offset(i as isize)).r = ss.r - s3;
                        (*b1.offset(i as isize)).i = ss.i;
                        if measure_time == 1 as ::core::ffi::c_int {
                            dtime(&raw mut Stime1);
                        }
                        r = 0.0f64;
                        'port_c_scope_21745: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_22164: {
                                    p1.r = 0.0f64;
                                    p1.i = 0.0f64;
                                    'port_c_scope_22167: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_22237: {
                                                p1.r += (*(*ac.offset(i1 as isize))
                                                    .offset(j as isize))
                                                .r * (*u.offset(j as isize)).r
                                                    - (*(*ac.offset(i1 as isize))
                                                        .offset(j as isize))
                                                    .i * (*u.offset(j as isize)).i;
                                                p1.i += (*(*ac.offset(i1 as isize))
                                                    .offset(j as isize))
                                                .r * (*u.offset(j as isize)).i
                                                    + (*(*ac.offset(i1 as isize))
                                                        .offset(j as isize))
                                                    .i * (*u.offset(j as isize)).r;
                                            }
                                            j += 1;
                                        }
                                    }
                                    (*p.offset(i1 as isize)).r = p1.r / u1.r;
                                    (*p.offset(i1 as isize)).i = p1.i / u1.r;
                                    r += (*u.offset(i1 as isize)).r * (*p.offset(i1 as isize)).r
                                        + (*u.offset(i1 as isize)).i * (*p.offset(i1 as isize)).i;
                                }
                                i1 += 1;
                            }
                        }
                        r = 0.5f64 * r / u2.r;
                        br = ar * r;
                        bi = -ai * r;
                        'port_c_scope_21749: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_22002: {
                                    tmp1.r = 0.5f64
                                        * ((*p.offset(i1 as isize)).r
                                            - (br * (*u.offset(i1 as isize)).r
                                                - bi * (*u.offset(i1 as isize)).i));
                                    tmp1.i = 0.5f64
                                        * ((*p.offset(i1 as isize)).i
                                            - (br * (*u.offset(i1 as isize)).i
                                                + bi * (*u.offset(i1 as isize)).r));
                                    (*q.offset(i1 as isize)).r = ar * tmp1.r - ai * tmp1.i;
                                    (*q.offset(i1 as isize)).i = ar * tmp1.i + ai * tmp1.r;
                                }
                                i1 += 1;
                            }
                        }
                        if measure_time == 1 as ::core::ffi::c_int {
                            'port_c_scope_21982: {
                                dtime(&raw mut Etime1);
                                time1 += Etime1 - Stime1;
                            }
                        }
                        if measure_time == 1 as ::core::ffi::c_int {
                            dtime(&raw mut Stime1);
                        }
                        'port_c_scope_21752: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_21777: {
                                    tmp1.r = (*u.offset(i1 as isize)).r;
                                    tmp1.i = (*u.offset(i1 as isize)).i;
                                    tmp2.r = (*q.offset(i1 as isize)).r;
                                    tmp2.i = (*q.offset(i1 as isize)).i;
                                    'port_c_scope_21782: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_21786: {
                                                (*(*ac.offset(i1 as isize)).offset(j1 as isize))
                                                    .r -= tmp1.r * (*q.offset(j1 as isize)).r
                                                    + tmp1.i * (*q.offset(j1 as isize)).i
                                                    + tmp2.r * (*u.offset(j1 as isize)).r
                                                    + tmp2.i * (*u.offset(j1 as isize)).i;
                                                (*(*ac.offset(i1 as isize)).offset(j1 as isize))
                                                    .i -= -tmp1.r * (*q.offset(j1 as isize)).i
                                                    + tmp1.i * (*q.offset(j1 as isize)).r
                                                    - tmp2.r * (*u.offset(j1 as isize)).i
                                                    + tmp2.i * (*u.offset(j1 as isize)).r;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        if measure_time == 1 as ::core::ffi::c_int {
                            'port_c_scope_21755: {
                                dtime(&raw mut Etime1);
                                time2 += Etime1 - Stime1;
                            }
                        }
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_20363: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_21641: {
                'port_c_scope_21642: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_21646: {
                            (*(*ad.offset(i as isize)).offset(j as isize)).r =
                                (*(*ac.offset(i as isize)).offset(j as isize)).r;
                            (*(*ad.offset(i as isize)).offset(j as isize)).i =
                                (*(*ac.offset(i as isize)).offset(j as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_21602: {
            printf(
                b"T0  myid=%2d time1 =%15.12f time2 =%15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                time1,
                time2,
            );
            printf(
                b"T0a myid=%2d time1a=%15.12f time1b=%15.12f time1c=%15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                time1a,
                time1b,
                time1c,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_21579: {
            dtime(&raw mut Etime);
            printf(
                b"T1 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_20367: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_21518: {
                *D.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    (*(*ad.offset(i as isize)).offset(i as isize)).r;
                *E.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    (*(*ad.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).r;
            }
            i += 1;
        }
    }
    if CGlobals::dste_flag == 0 as ::core::ffi::c_int {
        lapack_dstegr2(n as INTEGER, EVmax as INTEGER, D, E, ko, ac);
    } else if CGlobals::dste_flag == 1 as ::core::ffi::c_int {
        lapack_dstedc2(n as INTEGER, D, E, ko, ac);
    } else if CGlobals::dste_flag == 2 as ::core::ffi::c_int {
        lapack_dstevx2(
            n as INTEGER,
            EVmax as INTEGER,
            D,
            E,
            ko,
            ac,
            1 as ::core::ffi::c_int,
        );
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_21432: {
            dtime(&raw mut Etime);
            printf(
                b"T2   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_20371: {
        i = 2 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_21320: {
                (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i =
                    -(*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
                (*(*ad.offset(i as isize)).offset((i - 1 as ::core::ffi::c_int) as isize)).r =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                (*(*ad.offset(i as isize)).offset((i - 1 as ::core::ffi::c_int) as isize)).i =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
            }
            i += 1;
        }
    }
    'port_c_scope_20372: {
        k = *is1.offset(myid as isize);
        while k <= *ie1.offset(myid as isize) {
            'port_c_scope_20914: {
                'port_c_scope_20915: {
                    nn = 1 as ::core::ffi::c_int;
                    while nn <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_20919: {
                            if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                'port_c_scope_20922: {
                                    tmp1.r = 0.0f64;
                                    tmp1.i = 0.0f64;
                                    'port_c_scope_20925: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_21134: {
                                                tmp1.r += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .r - (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .i;
                                                tmp1.i += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .r + (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .i;
                                            }
                                            i += 1;
                                        }
                                    }
                                    ss.r = (*alphar.offset((n - nn) as isize) * tmp1.r
                                        - *alphai.offset((n - nn) as isize) * tmp1.i)
                                        / *uu.offset((n - nn) as isize);
                                    ss.i = (*alphar.offset((n - nn) as isize) * tmp1.i
                                        + *alphai.offset((n - nn) as isize) * tmp1.r)
                                        / *uu.offset((n - nn) as isize);
                                    'port_c_scope_20928: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_20932: {
                                                (*(*ac.offset(k as isize)).offset(i as isize)).r -=
                                                    ss.r * (*(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                    .r + ss.i
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i;
                                                (*(*ac.offset(k as isize)).offset(i as isize)).i -=
                                                    -ss.r
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i
                                                        + ss.i
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        nn += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_20889: {
            dtime(&raw mut Etime);
            printf(
                b"T3 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_20375: {
        j = *is1.offset(myid as isize);
        while j <= *ie1.offset(myid as isize) {
            'port_c_scope_20718: {
                sum = 0.0f64;
                'port_c_scope_20720: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_20800: {
                            sum += (*(*ac.offset(j as isize)).offset(i as isize)).r
                                * (*(*ac.offset(j as isize)).offset(i as isize)).r
                                + (*(*ac.offset(j as isize)).offset(i as isize)).i
                                    * (*(*ac.offset(j as isize)).offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                sum = 1.0f64 / sqrt(sum);
                'port_c_scope_20722: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_20726: {
                            (*(*ac.offset(j as isize)).offset(i as isize)).r =
                                (*(*ac.offset(j as isize)).offset(i as isize)).r * sum;
                            (*(*ac.offset(j as isize)).offset(i as isize)).i =
                                (*(*ac.offset(j as isize)).offset(i as isize)).i * sum;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_20693: {
            dtime(&raw mut Etime);
            printf(
                b"T4 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime - Stime,
            );
        }
    }
    if bcast_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_20626: {
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime);
            }
            BroadCast_ComplexMatrix(
                MPI_Current_Comm_WD,
                ac,
                n,
                is1,
                ie1,
                myid,
                numprocs,
                stat_send,
                request_send,
                request_recv,
            );
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_20631: {
                    dtime(&raw mut Etime);
                    printf(
                        b"T5 myid=%2d   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        myid,
                        Etime - Stime,
                    );
                }
            }
        }
    }
    'port_c_scope_20378: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_20544: {
                'port_c_scope_20545: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_20549: {
                            tmp1 = *(*ac.offset(i as isize)).offset(j as isize);
                            tmp2 = *(*ac.offset(j as isize)).offset(i as isize);
                            *(*ac.offset(i as isize)).offset(j as isize) = tmp2;
                            *(*ac.offset(j as isize)).offset(i as isize) = tmp1;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    'port_c_scope_20386: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_20470: {
                free(*ad.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ad as *mut ::core::ffi::c_void);
    free(b1 as *mut ::core::ffi::c_void);
    free(u as *mut ::core::ffi::c_void);
    free(uu as *mut ::core::ffi::c_void);
    free(p as *mut ::core::ffi::c_void);
    free(q as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(E as *mut ::core::ffi::c_void);
    free(alphar as *mut ::core::ffi::c_void);
    free(alphai as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_request_t,
        EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut ompi_request_null: ompi_predefined_request_t;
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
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
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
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
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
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
        pub(super) static mut Ucc: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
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
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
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
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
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
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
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
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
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
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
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
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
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
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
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
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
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
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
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
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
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
pub struct ompi_predefined_request_t {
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
