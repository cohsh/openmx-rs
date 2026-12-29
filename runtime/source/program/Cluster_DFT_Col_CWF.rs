// Original source: source/Cluster_DFT_Col_CWF.c.
// /**********************************************************************************
//   Cluster_DFT_Col_CWF.c:
//
//      Cluster_DFT_Col_CWF.c is a subroutine to calculate closest Wannier
//      functions to a given set of orbials in the cluster calculation
//      based on the collinear DFT.
//
//   Log of Cluster_DFT_Col_CWF.c:
//
//      29/May/2023  Released by T. Ozaki
//
// **********************************************************************************/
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
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;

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
    fn Overlap_Cluster_Ss(
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Ss: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        myworld1: ::core::ffi::c_int,
    );
    fn Hamiltonian_Cluster_Hs(
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        spin: ::core::ffi::c_int,
        myworld1: ::core::ffi::c_int,
    );
    fn weight_CWF2(
        e: ::core::ffi::c_double,
        ChemP: ::core::ffi::c_double,
        in0: ::core::ffi::c_double,
        in1: ::core::ffi::c_double,
        out0: ::core::ffi::c_double,
        out1: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn dsyevx_(
        JOBZ: *mut ::core::ffi::c_char,
        RANGE: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        VL: *mut ::core::ffi::c_double,
        VU: *mut ::core::ffi::c_double,
        IL: *mut INTEGER,
        IU: *mut INTEGER,
        ABSTOL: *mut ::core::ffi::c_double,
        M: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        Z: *mut ::core::ffi::c_double,
        LDZ: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        IWORK: *mut INTEGER,
        IFAIL: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dgemm_(
        transa: *mut ::core::ffi::c_char,
        transb: *mut ::core::ffi::c_char,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        k: *mut ::core::ffi::c_int,
        alpha: *mut ::core::ffi::c_double,
        a: *mut ::core::ffi::c_double,
        lda: *mut ::core::ffi::c_int,
        b: *mut ::core::ffi::c_double,
        ldb: *mut ::core::ffi::c_int,
        beta: *mut ::core::ffi::c_double,
        c__: *mut ::core::ffi::c_double,
        ldc: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn pdgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        ALPHA: *mut ::core::ffi::c_double,
        A: *mut ::core::ffi::c_double,
        IA: *mut ::core::ffi::c_int,
        JA: *mut ::core::ffi::c_int,
        DESCA: *mut ::core::ffi::c_int,
        B: *mut ::core::ffi::c_double,
        IB: *mut ::core::ffi::c_int,
        JB: *mut ::core::ffi::c_int,
        DESCB: *mut ::core::ffi::c_int,
        BETA: *mut ::core::ffi::c_double,
        C: *mut ::core::ffi::c_double,
        IC: *mut ::core::ffi::c_int,
        JC: *mut ::core::ffi::c_int,
        DESCC: *mut ::core::ffi::c_int,
    );
    fn pdgesvd_(
        jobu: *mut ::core::ffi::c_char,
        jobvt: *mut ::core::ffi::c_char,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        A: *mut ::core::ffi::c_double,
        ia: *mut ::core::ffi::c_int,
        ja: *mut ::core::ffi::c_int,
        descA: *mut ::core::ffi::c_int,
        s: *mut ::core::ffi::c_double,
        U: *mut ::core::ffi::c_double,
        iu: *mut ::core::ffi::c_int,
        ju: *mut ::core::ffi::c_int,
        descU: *mut ::core::ffi::c_int,
        VT: *mut ::core::ffi::c_double,
        ivt: *mut ::core::ffi::c_int,
        jvt: *mut ::core::ffi::c_int,
        descVT: *mut ::core::ffi::c_int,
        work: *mut ::core::ffi::c_double,
        lwork: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn Cblacs_barrier(_: ::core::ffi::c_int, _: *mut ::core::ffi::c_char);
    fn numroc_(
        n: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        iproc: *mut ::core::ffi::c_int,
        isrcproc: *mut ::core::ffi::c_int,
        nprocs: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Csys2blacs_handle(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn Cblacs_gridinit(
        context: *mut ::core::ffi::c_int,
        order: *mut ::core::ffi::c_char,
        np_row: ::core::ffi::c_int,
        np_col: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn Cfree_blacs_system_handle(ISysCtxt: ::core::ffi::c_int);
    fn Cblacs_gridexit(context: ::core::ffi::c_int);
    fn Save_EVec_CWF2W90(
        mode: *mut ::core::ffi::c_char,
        fname: *mut ::core::ffi::c_char,
        RealEVec: *mut ::core::ffi::c_double,
        CompEVec: *mut dcomplex,
        Full_EVec: *mut dcomplex,
        n: ::core::ffi::c_int,
        MinN: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        myid2: ::core::ffi::c_int,
        numprocs2: ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        comm: MPI_Comm,
    );
    fn Save_EIGENVAL_CWF2W90(
        fname: *mut ::core::ffi::c_char,
        EIGEN: *mut ::core::ffi::c_double,
        MinN: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        myid2: ::core::ffi::c_int,
    );
    fn Save_Projection_Matrix(
        mode: *mut ::core::ffi::c_char,
        r#fn: *mut ::core::ffi::c_char,
        RealA: *mut ::core::ffi::c_double,
        CompA: *mut dcomplex,
        Full_EVec: *mut dcomplex,
        MinN: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        TNum_CWFs: ::core::ffi::c_int,
        nblk_CWF3: ::core::ffi::c_int,
        na_rows_CWF3: ::core::ffi::c_int,
        na_cols_CWF3: ::core::ffi::c_int,
        np_rows_CWF3: ::core::ffi::c_int,
        np_cols_CWF3: ::core::ffi::c_int,
        my_prow_CWF3: ::core::ffi::c_int,
        my_pcol_CWF3: ::core::ffi::c_int,
        comm: MPI_Comm,
    );
    fn solve_evp_real_(
        n1: *mut ::core::ffi::c_int,
        n2: *mut ::core::ffi::c_int,
        Cs: *mut ::core::ffi::c_double,
        na_rows1: *mut ::core::ffi::c_int,
        a: *mut ::core::ffi::c_double,
        Ss: *mut ::core::ffi::c_double,
        na_rows2: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
    );
    fn elpa_solve_evp_real_2stage_double_impl_(
        n1: *mut ::core::ffi::c_int,
        n2: *mut ::core::ffi::c_int,
        Cs: *mut ::core::ffi::c_double,
        na_rows1: *mut ::core::ffi::c_int,
        a: *mut ::core::ffi::c_double,
        Ss: *mut ::core::ffi::c_double,
        na_rows2: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        na_cols1: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
        mpiworld: *mut ::core::ffi::c_int,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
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
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type EXX_t = EXX_Struct;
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
pub const MPI_IN_PLACE: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const LAPACK_ABSTOL: ::core::ffi::c_double = 6.0e-15f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_Col_CWF(
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
    mut myworld1: ::core::ffi::c_int,
    mut NPROCS_ID1: *mut ::core::ffi::c_int,
    mut Comm_World1: *mut ::core::ffi::c_int,
    mut NPROCS_WD1: *mut ::core::ffi::c_int,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut MP: *mut ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut Ss: *mut ::core::ffi::c_double,
    mut Cs: *mut ::core::ffi::c_double,
    mut Hs: *mut ::core::ffi::c_double,
    mut CDM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut PDM1: *mut ::core::ffi::c_double,
    mut size_H1: ::core::ffi::c_int,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut HOMO0: ::core::ffi::c_int = 0;
    let mut HOMO1: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut ires: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut MinN: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut bcast_flag: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut time0: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut OneD_Mat1: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut my_sum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum3: ::core::ffi::c_double = 0.;
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut FermiF2: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut diffF: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut res: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut weight: ::core::ffi::c_double = 0.;
    let mut out0: ::core::ffi::c_double = 0.;
    let mut out1: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut world_Snd: ::core::ffi::c_int = 0;
    let mut world_Rcv: ::core::ffi::c_int = 0;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut file_EV: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".EV\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut il: ::core::ffi::c_int = 0;
    let mut jl: ::core::ffi::c_int = 0;
    let mut prow: ::core::ffi::c_int = 0;
    let mut pcol: ::core::ffi::c_int = 0;
    let mut brow: ::core::ffi::c_int = 0;
    let mut bcol: ::core::ffi::c_int = 0;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut alpha: ::core::ffi::c_double = 1.0f64;
    let mut beta: ::core::ffi::c_double = 0.0f64;
    let mut LOCr: ::core::ffi::c_int = 0;
    let mut LOCc: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_int = 0;
    let mut irow: ::core::ffi::c_int = 0;
    let mut icol: ::core::ffi::c_int = 0;
    let mut C_spin_i1: ::core::ffi::c_double = 0.;
    let mut mC_spin_i1: ::core::ffi::c_double = 0.;
    let mut sp: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Max_Num_Snd_EV: ::core::ffi::c_int = 0;
    let mut Max_Num_Rcv_EV: ::core::ffi::c_int = 0;
    let mut Num_Snd_EV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Num_Rcv_EV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Snd_i: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Snd_j: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Rcv_i: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Rcv_j: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut EVec_Snd: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EVec_Rcv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut Full_EVec: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    CGlobals::DM_func = 0.0f64;
    'port_c_scope_11279: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_30378: {
                'port_c_scope_30379: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNum_CWFs {
                        'port_c_scope_30383: {
                            *(*CGlobals::CWF_Charge.offset(spin as isize)).offset(i as isize) =
                                0.0f64;
                            *(*CGlobals::CWF_Energy.offset(spin as isize)).offset(i as isize) =
                                0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
    if myid0 == 0 as ::core::ffi::c_int {
        'port_c_scope_30319: {
            printf(
                b"\n<Calculation of Closest Wannier Functions>\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_24073: {
            AllocateArrays_Col_QAO();
            time1 = Calc_Hybrid_AO_Col(CntOLP, nh, CDM);
        }
    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
        'port_c_scope_24076: {
            time1 = Calc_MO_in_Bulk_Col(CntOLP, nh, CGlobals::ParDM);
        }
    }
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11289: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_24038: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = n + 2 as ::core::ffi::c_int;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    Num_Snd_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    Num_Rcv_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    if SpinP_switch == 0 as ::core::ffi::c_int {
        spin_degeneracy = 2.0f64;
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        spin_degeneracy = 1.0f64;
    }
    TZ = 0.0f64;
    'port_c_scope_11298: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_23904: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    if numprocs1 <= n {
        'port_c_scope_23753: {
            av_num = n as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            'port_c_scope_23822: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_23844: {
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
            *ie1.offset((numprocs1 - 1 as ::core::ffi::c_int) as isize) = n;
        }
    } else {
        'port_c_scope_23754: {
            'port_c_scope_23755: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_23790: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_23756: {
                ID = n;
                while ID < numprocs1 {
                    'port_c_scope_23760: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_23730: {
            Overlap_Cluster_Ss(CntOLP, Cs, MP, myworld1);
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 == 1 as ::core::ffi::c_int {
        'port_c_scope_23673: {
            Hamiltonian_Cluster_Hs(
                *nh.offset(0 as ::core::ffi::c_int as isize),
                Hs,
                MP,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    } else {
        'port_c_scope_23674: {
            'port_c_scope_23675: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_23679: {
                        Hamiltonian_Cluster_Hs(*nh.offset(spin as isize), Hs, MP, spin, myworld1);
                    }
                    spin += 1;
                }
            }
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_23272: {
            MPI_Comm_split(
                *MPI_CommWD1.offset(myworld1 as isize),
                CGlobals::my_pcol,
                CGlobals::my_prow,
                &raw mut mpi_comm_rows,
            );
            MPI_Comm_split(
                *MPI_CommWD1.offset(myworld1 as isize),
                CGlobals::my_prow,
                CGlobals::my_pcol,
                &raw mut mpi_comm_cols,
            );
            mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
            mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
            if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_23530: {
                    solve_evp_real_(
                        &raw mut n,
                        &raw mut n,
                        Cs,
                        &raw mut CGlobals::na_rows,
                        (*ko.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        Ss,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                    );
                }
            } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                'port_c_scope_23533: {
                    let mut mpiworld: ::core::ffi::c_int = 0;
                    mpiworld = MPI_Comm_c2f(*MPI_CommWD1.offset(myworld1 as isize));
                    elpa_solve_evp_real_2stage_double_impl_(
                        &raw mut n,
                        &raw mut n,
                        Cs,
                        &raw mut CGlobals::na_rows,
                        (*ko.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        Ss,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::na_cols,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                        &raw mut mpiworld,
                    );
                }
            }
            MPI_Comm_free(&raw mut mpi_comm_rows);
            MPI_Comm_free(&raw mut mpi_comm_cols);
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
                'port_c_scope_23474: {
                    'port_c_scope_23475: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= n {
                            'port_c_scope_23479: {
                                printf(
                                    b"  Eigenvalues of OLP  %2d  %18.15f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    l,
                                    *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(l as isize),
                                );
                                fflush(CGlobals::stdout);
                            }
                            l += 1;
                        }
                    }
                }
            }
            'port_c_scope_23282: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_23441: {
                        if *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize)
                            < 0.0f64
                        {
                            *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize) =
                                1.0e-10f64;
                        }
                    }
                    l += 1;
                }
            }
            'port_c_scope_23283: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_23404: {
                        *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize) = 1.0f64
                            / sqrt(
                                *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize),
                            );
                    }
                    l += 1;
                }
            }
            'port_c_scope_23284: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows {
                    'port_c_scope_23305: {
                        'port_c_scope_23306: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols {
                                'port_c_scope_23310: {
                                    jg = CGlobals::np_cols * CGlobals::nblk * (j / CGlobals::nblk)
                                        + j % CGlobals::nblk
                                        + (CGlobals::np_cols + CGlobals::my_pcol)
                                            % CGlobals::np_cols
                                            * CGlobals::nblk
                                        + 1 as ::core::ffi::c_int;
                                    *Ss.offset((j * CGlobals::na_rows + i) as isize) = *Ss
                                        .offset((j * CGlobals::na_rows + i) as isize)
                                        * *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(jg as isize);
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
    if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_23030: {
            'port_c_scope_23056: {
                i = n;
                while 1 as ::core::ffi::c_int <= i {
                    e = *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize)
                        - CGlobals::ChemP;
                    out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
                    if e < out1 {
                        break;
                    }
                    i -= 1;
                }
            }
            MaxN = i;
            'port_c_scope_23058: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    e = *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize)
                        - CGlobals::ChemP;
                    out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
                    if out0 < e {
                        break;
                    }
                    i += 1;
                }
            }
            MinN = i;
            CGlobals::TNum_PAOs = n;
            CGlobals::Num_KS_states_CWF = MaxN - MinN + 1 as ::core::ffi::c_int;
            if myid0 == Host_ID {
                'port_c_scope_23136: {
                    printf(
                        b"  MinN=%2d MaxN=%2d (MaxN-MinN+1)=%2d TNum_CWFs=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        MinN,
                        MaxN,
                        MaxN - MinN + 1 as ::core::ffi::c_int,
                        CGlobals::TNum_CWFs,
                    );
                }
            }
            if MaxN < MinN {
                'port_c_scope_23103: {
                    if myid0 == Host_ID {
                        'port_c_scope_23115: {
                            printf(
                                b"Could not find any state to be included.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"Parameters for CWF disentangling must be improper.\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::Num_KS_states_CWF < CGlobals::TNum_CWFs {
                'port_c_scope_23066: {
                    if myid0 == Host_ID {
                        'port_c_scope_23080: {
                            printf(
                                b"(MaxN-MinN+1) should be larger than TNum_CWFs.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"Parameters for CWF disentangling must be improper.\n\0"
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
    } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_23033: {
            CGlobals::TNum_PAOs = n;
            MinN = 1 as ::core::ffi::c_int;
            MaxN = n;
            CGlobals::Num_KS_states_CWF = MaxN;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if numprocs1 <= MaxN {
        'port_c_scope_22876: {
            av_num = MaxN as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            'port_c_scope_22944: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_22966: {
                        *is2.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is2.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie2.offset((numprocs1 - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_22877: {
            'port_c_scope_22878: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_22912: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_22879: {
                ID = MaxN;
                while ID < numprocs1 {
                    'port_c_scope_22883: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_11307: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_22850: {
                *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_11308: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows {
            'port_c_scope_22735: {
                ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                    + i % CGlobals::nblk
                    + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows * CGlobals::nblk
                    + 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_22738: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs1 {
                        if *is2.offset(ID as isize) <= ig && ig <= *ie2.offset(ID as isize) {
                            po = 1 as ::core::ffi::c_int;
                            ID0 = ID;
                            break;
                        } else {
                            ID += 1;
                        }
                    }
                }
                if po == 1 as ::core::ffi::c_int {
                    *Num_Snd_EV.offset(ID0 as isize) += CGlobals::na_cols;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11309: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_22608: {
                IDS = (myid1 + ID) % numprocs1;
                IDR = (myid1 - ID + numprocs1) % numprocs1;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_22613: {
                        MPI_Isend(
                            Num_Snd_EV.offset(IDS as isize) as *mut ::core::ffi::c_int
                                as *const ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            IDS,
                            999 as ::core::ffi::c_int,
                            *MPI_CommWD1.offset(myworld1 as isize),
                            &raw mut request,
                        );
                        MPI_Recv(
                            Num_Rcv_EV.offset(IDR as isize) as *mut ::core::ffi::c_int
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            IDR,
                            999 as ::core::ffi::c_int,
                            *MPI_CommWD1.offset(myworld1 as isize),
                            &raw mut stat,
                        );
                        MPI_Wait(&raw mut request, &raw mut stat);
                    }
                } else {
                    'port_c_scope_22614: {
                        *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                    }
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
    Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
    'port_c_scope_11312: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_22552: {
                if Max_Num_Snd_EV < *Num_Snd_EV.offset(ID as isize) {
                    Max_Num_Snd_EV = *Num_Snd_EV.offset(ID as isize);
                }
                if Max_Num_Rcv_EV < *Num_Rcv_EV.offset(ID as isize) {
                    Max_Num_Rcv_EV = *Num_Rcv_EV.offset(ID as isize);
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV += 1;
    Max_Num_Rcv_EV += 1;
    index_Snd_i = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Snd_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    index_Snd_j = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Snd_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    EVec_Snd = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_Num_Snd_EV as size_t),
    ) as *mut ::core::ffi::c_double;
    index_Rcv_i = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Rcv_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    index_Rcv_j = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Rcv_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    EVec_Rcv = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_Num_Rcv_EV as size_t),
    ) as *mut ::core::ffi::c_double;
    if CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_22449: {
            Full_EVec = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(MaxN as size_t)
                    .wrapping_mul(n as size_t),
            ) as *mut dcomplex;
        }
    } else {
        'port_c_scope_22450: {
            Full_EVec =
                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(1 as size_t))
                    as *mut dcomplex;
        }
    }
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_22268: {
            PrintMemory(
                b"Cluster_DFT_Col: is1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: ie1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Snd_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Snd_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Rcv_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Rcv_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: EVec_Snd\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: EVec_Rcv\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    if CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_22234: {
            let mut operate: [::core::ffi::c_char; 1000] = [0; 1000];
            sprintf(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"%s%s_evec\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            mkdir(
                &raw mut operate as *mut ::core::ffi::c_char,
                0o775 as __mode_t,
            );
        }
    }
    'port_c_scope_11325: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_22198: {
                'port_c_scope_22199: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_22203: {
                            *(*ko.offset(spin as isize)).offset(i1 as isize) = 10000.0f64;
                        }
                        i1 += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    spin = myworld1;
    loop {
        'port_c_scope_11328: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                'port_c_scope_22169: {
                    *Cs.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1,
            b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut alpha,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
            Ss,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            &raw mut beta,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        );
        'port_c_scope_11331: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows * CGlobals::na_cols {
                'port_c_scope_22095: {
                    *Hs.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1,
            b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut alpha,
            Ss,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
            &raw mut beta,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        );
        MPI_Comm_split(
            *MPI_CommWD1.offset(myworld1 as isize),
            CGlobals::my_pcol,
            CGlobals::my_prow,
            &raw mut mpi_comm_rows,
        );
        MPI_Comm_split(
            *MPI_CommWD1.offset(myworld1 as isize),
            CGlobals::my_prow,
            CGlobals::my_pcol,
            &raw mut mpi_comm_cols,
        );
        mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
        mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
        if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
            'port_c_scope_21851: {
                solve_evp_real_(
                    &raw mut n,
                    &raw mut MaxN,
                    Hs,
                    &raw mut CGlobals::na_rows,
                    (*ko.offset(spin as isize)).offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    Cs,
                    &raw mut CGlobals::na_rows,
                    &raw mut CGlobals::nblk,
                    &raw mut mpi_comm_rows_int,
                    &raw mut mpi_comm_cols_int,
                );
            }
        } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
            'port_c_scope_21854: {
                let mut mpiworld: ::core::ffi::c_int = 0;
                mpiworld = MPI_Comm_c2f(*MPI_CommWD1.offset(myworld1 as isize));
                elpa_solve_evp_real_2stage_double_impl_(
                    &raw mut n,
                    &raw mut MaxN,
                    Hs,
                    &raw mut CGlobals::na_rows,
                    (*ko.offset(spin as isize)).offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    Cs,
                    &raw mut CGlobals::na_rows,
                    &raw mut CGlobals::nblk,
                    &raw mut CGlobals::na_cols,
                    &raw mut mpi_comm_rows_int,
                    &raw mut mpi_comm_cols_int,
                    &raw mut mpiworld,
                );
            }
        }
        MPI_Comm_free(&raw mut mpi_comm_rows);
        MPI_Comm_free(&raw mut mpi_comm_cols);
        'port_c_scope_11345: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows * CGlobals::na_cols {
                *Hs.offset(i as isize) = 0.0f64;
                i += 1;
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1,
            b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut alpha,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
            Ss,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            &raw mut beta,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        );
        'port_c_scope_11348: {
            ID = 0 as ::core::ffi::c_int;
            while ID < numprocs1 {
                'port_c_scope_21068: {
                    IDS = (myid1 + ID) % numprocs1;
                    IDR = (myid1 - ID + numprocs1) % numprocs1;
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_21072: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows {
                            'port_c_scope_21525: {
                                ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                                    + i % CGlobals::nblk
                                    + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows
                                        * CGlobals::nblk
                                    + 1 as ::core::ffi::c_int;
                                if *is2.offset(IDS as isize) <= ig
                                    && ig <= *ie2.offset(IDS as isize)
                                {
                                    'port_c_scope_21529: {
                                        'port_c_scope_21530: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_21534: {
                                                    jg = CGlobals::np_cols
                                                        * CGlobals::nblk
                                                        * (j / CGlobals::nblk)
                                                        + j % CGlobals::nblk
                                                        + (CGlobals::np_cols + CGlobals::my_pcol)
                                                            % CGlobals::np_cols
                                                            * CGlobals::nblk
                                                        + 1 as ::core::ffi::c_int;
                                                    *index_Snd_i.offset(k as isize) = ig;
                                                    *index_Snd_j.offset(k as isize) = jg;
                                                    *EVec_Snd.offset(k as isize) = *Hs.offset(
                                                        (j * CGlobals::na_rows + i) as isize,
                                                    );
                                                    k += 1;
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
                    if ID != 0 as ::core::ffi::c_int {
                        'port_c_scope_21154: {
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21479: {
                                    MPI_Isend(
                                        index_Snd_i as *const ::core::ffi::c_void,
                                        *Num_Snd_EV.offset(IDS as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDS,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut request,
                                    );
                                }
                            }
                            if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21439: {
                                    MPI_Recv(
                                        index_Rcv_i as *mut ::core::ffi::c_void,
                                        *Num_Rcv_EV.offset(IDR as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut stat,
                                    );
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21422: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21382: {
                                    MPI_Isend(
                                        index_Snd_j as *const ::core::ffi::c_void,
                                        *Num_Snd_EV.offset(IDS as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDS,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut request,
                                    );
                                }
                            }
                            if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21342: {
                                    MPI_Recv(
                                        index_Rcv_j as *mut ::core::ffi::c_void,
                                        *Num_Rcv_EV.offset(IDR as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut stat,
                                    );
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21325: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21284: {
                                    MPI_Isend(
                                        EVec_Snd as *const ::core::ffi::c_void,
                                        *Num_Snd_EV.offset(IDS as isize),
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDS,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut request,
                                    );
                                }
                            }
                            if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21243: {
                                    MPI_Recv(
                                        EVec_Rcv as *mut ::core::ffi::c_void,
                                        *Num_Rcv_EV.offset(IDR as isize),
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut stat,
                                    );
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_21223: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_21155: {
                            'port_c_scope_21156: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *Num_Snd_EV.offset(IDS as isize) {
                                    'port_c_scope_21160: {
                                        *index_Rcv_i.offset(k as isize) =
                                            *index_Snd_i.offset(k as isize);
                                        *index_Rcv_j.offset(k as isize) =
                                            *index_Snd_j.offset(k as isize);
                                        *EVec_Rcv.offset(k as isize) = *EVec_Snd.offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_21074: {
                        k = 0 as ::core::ffi::c_int;
                        while k < *Num_Rcv_EV.offset(IDR as isize) {
                            'port_c_scope_21078: {
                                ig = *index_Rcv_i.offset(k as isize);
                                jg = *index_Rcv_j.offset(k as isize);
                                m = (ig - *is2.offset(myid1 as isize)) * n
                                    + (jg - 1 as ::core::ffi::c_int);
                                *(*EVec1.offset(spin as isize)).offset(m as isize) =
                                    *EVec_Rcv.offset(k as isize);
                            }
                            k += 1;
                        }
                    }
                }
                ID += 1;
            }
        }
        if CGlobals::cwf2w90_output_flag != 0 {
            'port_c_scope_20943: {
                let mut fname_EVec: [::core::ffi::c_char; 500] = [0; 500];
                let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
                sprintf(
                    &raw mut fname_EVec as *mut ::core::ffi::c_char,
                    b"%s%s_evec/evec_%d_%d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    spin,
                    0 as ::core::ffi::c_int,
                );
                Save_EVec_CWF2W90(
                    b"real\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut fname_EVec as *mut ::core::ffi::c_char,
                    *EVec1.offset(spin as isize),
                    &raw mut ctmp,
                    Full_EVec,
                    n,
                    MinN,
                    MaxN,
                    myid1,
                    numprocs1,
                    is2,
                    ie2,
                    *MPI_CommWD1.offset(myworld1 as isize),
                );
                let mut fname_EVal: [::core::ffi::c_char; 500] = [0; 500];
                sprintf(
                    &raw mut fname_EVal as *mut ::core::ffi::c_char,
                    b"%s%s_evec/eval_%d_%d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    spin,
                    0 as ::core::ffi::c_int,
                );
                Save_EIGENVAL_CWF2W90(
                    &raw mut fname_EVal as *mut ::core::ffi::c_char,
                    *ko.offset(spin as isize),
                    MinN,
                    MaxN,
                    myid1,
                );
            }
        }
        if !(SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
        Hamiltonian_Cluster_Hs(*nh.offset(spin as isize), Hs, MP, spin, spin);
    }
    'port_c_scope_11353: {
        sp = 0 as ::core::ffi::c_int;
        while sp <= SpinP_switch {
            'port_c_scope_20829: {
                MPI_Bcast(
                    (*ko.offset(sp as isize)).offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    MaxN,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    *Comm_World_StartID1.offset(sp as isize),
                    CGlobals::mpi_comm_level1,
                );
            }
            sp += 1;
        }
    }
    time6 += Calc_CWF_Cluster_Col(
        myid0,
        numprocs0,
        myid1,
        numprocs1,
        myworld1,
        size_H1,
        is2,
        ie2,
        MP,
        n,
        MinN,
        MaxN,
        MPI_CommWD1,
        Comm_World_StartID1,
        CntOLP,
        ko,
        EVec1,
        Full_EVec,
    );
    free(Full_EVec as *mut ::core::ffi::c_void);
    free(EVec_Rcv as *mut ::core::ffi::c_void);
    free(index_Rcv_j as *mut ::core::ffi::c_void);
    free(index_Rcv_i as *mut ::core::ffi::c_void);
    free(EVec_Snd as *mut ::core::ffi::c_void);
    free(index_Snd_j as *mut ::core::ffi::c_void);
    free(index_Snd_i as *mut ::core::ffi::c_void);
    free(Num_Rcv_EV as *mut ::core::ffi::c_void);
    free(Num_Snd_EV as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_11401: {
            FreeArrays_Col_QAO();
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Calc_CWF_Cluster_Col(
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut numprocs1: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut MinN: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut Full_EVec: *mut dcomplex,
) -> ::core::ffi::c_double {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut TNum_CWFs: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut NumCWFs: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut mmin: ::core::ffi::c_int = 0;
    let mut mmax: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut EVec1_size: ::core::ffi::c_int = 0;
    let mut Max_EVec1_size: ::core::ffi::c_int = 0;
    let mut sp: ::core::ffi::c_int = 0;
    let mut int_data: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut gidx: ::core::ffi::c_int = 0;
    let mut Lidx: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut dim: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut pnum: ::core::ffi::c_int = 0;
    let mut idx: ::core::ffi::c_int = 0;
    let mut MP2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut mpi_info: [::core::ffi::c_int; 5] = [0; 5];
    let mut fp_Hop_ok: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_Hop: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut w1: ::core::ffi::c_double = 1.0e-10f64;
    let mut e: ::core::ffi::c_double = 0.;
    let mut in0: ::core::ffi::c_double = 0.;
    let mut in1: ::core::ffi::c_double = 0.;
    let mut out0: ::core::ffi::c_double = 0.;
    let mut out1: ::core::ffi::c_double = 0.;
    let mut weight: ::core::ffi::c_double = 0.;
    let mut dif: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut TmpEVec1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut InProd: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut InProd_BasisFunc: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut S1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Cs: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hs: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Vs: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Ws: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut WFs: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EVs_PAO: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hop: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut num_zero_sv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut rank: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut Sum_Charges: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Sum_Energies: [::core::ffi::c_double; 2] = [0.; 2];
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut alpha: ::core::ffi::c_double = 1.0f64;
    let mut beta: ::core::ffi::c_double = 0.0f64;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    dtime(&raw mut stime);
    MP2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_20696: {
            TNum_CWFs = 0 as ::core::ffi::c_int;
            'port_c_scope_20739: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_20743: {
                        *MP2.offset(Gc_AN as isize) = TNum_CWFs;
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        TNum_CWFs += *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                    }
                    Gc_AN += 1;
                }
            }
        }
    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
        'port_c_scope_20699: {
            TNum_CWFs = 0 as ::core::ffi::c_int;
            'port_c_scope_20701: {
                gidx = 0 as ::core::ffi::c_int;
                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                    'port_c_scope_20705: {
                        *MP2.offset(gidx as isize) = TNum_CWFs;
                        TNum_CWFs += *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                    }
                    gidx += 1;
                }
            }
        }
    }
    Allocate_Free_Cluster_Col_CWF(
        1 as ::core::ffi::c_int,
        myworld1,
        MPI_CommWD1,
        n,
        MaxN,
        TNum_CWFs,
        &raw mut Cs,
        &raw mut Hs,
        &raw mut Vs,
        &raw mut Ws,
        &raw mut EVs_PAO,
        &raw mut WFs,
    );
    EVec1_size = 0 as ::core::ffi::c_int;
    'port_c_scope_11769: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_20611: {
                if EVec1_size
                    < n * (*ie2.offset(ID as isize) - *is2.offset(ID as isize)
                        + 1 as ::core::ffi::c_int)
                {
                    EVec1_size = n
                        * (*ie2.offset(ID as isize) - *is2.offset(ID as isize)
                            + 1 as ::core::ffi::c_int);
                }
            }
            ID += 1;
        }
    }
    MPI_Allreduce(
        &raw mut EVec1_size as *const ::core::ffi::c_void,
        &raw mut Max_EVec1_size as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    TmpEVec1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_EVec1_size as size_t),
    ) as *mut ::core::ffi::c_double;
    InProd = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_EVec1_size as size_t),
    ) as *mut ::core::ffi::c_double;
    InProd_BasisFunc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_EVec1_size as size_t),
    ) as *mut ::core::ffi::c_double;
    C2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    S1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11776: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            let fresh0 = &raw mut *S1.offset(i as isize);
            *fresh0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_double;
            i += 1;
        }
    }
    sv = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    Hop = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11779: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_20399: {
                let fresh1 = &raw mut *Hop.offset(spin as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((TNum_CWFs * TNum_CWFs) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_20401: {
                    p = 0 as ::core::ffi::c_int;
                    while p < TNum_CWFs * TNum_CWFs {
                        *(*Hop.offset(spin as isize)).offset(p as isize) = 0.0f64;
                        p += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    lwork = -(1 as ::core::ffi::c_int);
    pdgesvd_(
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut MaxN,
        &raw mut TNum_CWFs,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
        sv,
        Ws,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
        Vs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::desc_CWF1 as *mut ::core::ffi::c_int,
        &raw mut tmp,
        &raw mut lwork,
        &raw mut info,
    );
    lwork = tmp as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    work = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(lwork as size_t),
    ) as *mut ::core::ffi::c_double;
    spin = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_17170: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_CWF4 * CGlobals::na_cols_CWF4 {
                'port_c_scope_17174: {
                    *Cs.offset(i as isize) = 0.0f64;
                    *Hs.offset(i as isize) = 0.0f64;
                    *Ws.offset(i as isize) = 0.0f64;
                    *Vs.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        'port_c_scope_11786: {
            ID = 0 as ::core::ffi::c_int;
            while ID < numprocs0 {
                'port_c_scope_18896: {
                    if ID == myid0 {
                        'port_c_scope_20228: {
                            if numprocs0 != 1 as ::core::ffi::c_int {
                                spin = myworld1;
                            }
                            ID1 = myid1;
                            num = n
                                * (*ie2.offset(ID1 as isize) - *is2.offset(ID1 as isize)
                                    + 1 as ::core::ffi::c_int);
                            mpi_info[0 as ::core::ffi::c_int as usize] = spin;
                            mpi_info[1 as ::core::ffi::c_int as usize] = ID1;
                            mpi_info[2 as ::core::ffi::c_int as usize] = num;
                            mpi_info[3 as ::core::ffi::c_int as usize] = *is2.offset(ID1 as isize);
                            mpi_info[4 as ::core::ffi::c_int as usize] = *ie2.offset(ID1 as isize);
                        }
                    }
                    MPI_Bcast(
                        (&raw mut mpi_info as *mut ::core::ffi::c_int)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int
                            as *mut ::core::ffi::c_void,
                        5 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                        ID,
                        CGlobals::mpi_comm_level1,
                    );
                    spin = mpi_info[0 as ::core::ffi::c_int as usize];
                    ID1 = mpi_info[1 as ::core::ffi::c_int as usize];
                    num = mpi_info[2 as ::core::ffi::c_int as usize];
                    mmin = mpi_info[3 as ::core::ffi::c_int as usize];
                    mmax = mpi_info[4 as ::core::ffi::c_int as usize];
                    'port_c_scope_18904: {
                        p = 0 as ::core::ffi::c_int;
                        while p < Max_EVec1_size {
                            'port_c_scope_20142: {
                                *InProd.offset(p as isize) = 0.0f64;
                                *InProd_BasisFunc.offset(p as isize) = 0.0f64;
                            }
                            p += 1;
                        }
                    }
                    if num != 0 as ::core::ffi::c_int {
                        'port_c_scope_18907: {
                            if ID == myid0 {
                                'port_c_scope_20101: {
                                    'port_c_scope_20102: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < num {
                                            'port_c_scope_20106: {
                                                *TmpEVec1.offset(i as isize) = *(*EVec1
                                                    .offset(spin as isize))
                                                .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                            MPI_Bcast(
                                TmpEVec1.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                num,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                            if myworld1 == spin && numprocs0 != 1 as ::core::ffi::c_int
                                || numprocs0 == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_19910: {
                                    'port_c_scope_19911: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::na_cols_CWF4 {
                                            'port_c_scope_19915: {
                                                m1 = CGlobals::np_cols_CWF4
                                                    * CGlobals::nblk_CWF4
                                                    * (j / CGlobals::nblk_CWF4)
                                                    + j % CGlobals::nblk_CWF4
                                                    + (CGlobals::np_cols_CWF4
                                                        + CGlobals::my_pcol_CWF4)
                                                        % CGlobals::np_cols_CWF4
                                                        * CGlobals::nblk_CWF4;
                                                if mmin - 1 as ::core::ffi::c_int <= m1
                                                    && m1 <= mmax - 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19919: {
                                                        'port_c_scope_19920: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < CGlobals::na_rows_CWF4 {
                                                                'port_c_scope_19924: {
                                                                    ig = CGlobals::np_rows_CWF4
                                                                        * CGlobals::nblk_CWF4
                                                                        * (i / CGlobals::nblk_CWF4)
                                                                        + i % CGlobals::nblk_CWF4
                                                                        + (CGlobals::np_rows_CWF4
                                                                            + CGlobals::my_prow_CWF4)
                                                                            % CGlobals::np_rows_CWF4
                                                                            * CGlobals::nblk_CWF4;
                                                                    *EVs_PAO.offset((j * CGlobals::na_rows_CWF4 + i) as isize) = *TmpEVec1
                                                                        .offset(
                                                                            ((m1 - mmin + 1 as ::core::ffi::c_int) * n + ig) as isize,
                                                                        );
                                                                }
                                                                i += 1;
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
                            'port_c_scope_18911: {
                                m = 0 as ::core::ffi::c_int;
                                while m <= mmax - mmin {
                                    'port_c_scope_19670: {
                                        'port_c_scope_19671: {
                                            Mc_AN = 1 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_19675: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    wan1 = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(wan1 as isize);
                                                    'port_c_scope_19679: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno1 {
                                                            'port_c_scope_19683: {
                                                                sum = 0.0f64;
                                                                'port_c_scope_19685: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_19718: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            wan2 = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    wan2 as isize,
                                                                                );
                                                                            'port_c_scope_19722: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_19769: {
                                                                                        m1 = m * n
                                                                                            + (*MP.offset(Gh_AN as isize) - 1 as ::core::ffi::c_int
                                                                                                + j);
                                                                                        *C2.offset(j as isize) = *TmpEVec1.offset(m1 as isize);
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_19723: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_19727: {
                                                                                        sum
                                                                                            += *(*(*(*OLP0.offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) * *C2.offset(j as isize);
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                                p = m * n
                                                                    + *MP.offset(Gc_AN as isize)
                                                                    - 1 as ::core::ffi::c_int
                                                                    + i;
                                                                *InProd_BasisFunc
                                                                    .offset(p as isize) = sum;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                    }
                                    m += 1;
                                }
                            }
                            MPI_Allreduce(
                                MPI_IN_PLACE,
                                InProd_BasisFunc.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                (mmax - mmin + 1 as ::core::ffi::c_int) * n,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                    as MPI_Op,
                                CGlobals::mpi_comm_level1,
                            );
                            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_19141: {
                                    'port_c_scope_19443: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m <= mmax - mmin {
                                            'port_c_scope_19447: {
                                                'port_c_scope_19448: {
                                                    Mc_AN = 1 as ::core::ffi::c_int;
                                                    while Mc_AN <= CGlobals::Matomnum {
                                                        'port_c_scope_19452: {
                                                            Gc_AN = *CGlobals::M2G
                                                                .offset(Mc_AN as isize);
                                                            wan1 = *CGlobals::WhatSpecies
                                                                .offset(Gc_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan1 as isize);
                                                            NumCWFs = *CGlobals::CWF_Num_predefined
                                                                .offset(wan1 as isize);
                                                            'port_c_scope_19457: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < NumCWFs {
                                                                    'port_c_scope_19461: {
                                                                        sum = 0.0f64;
                                                                        'port_c_scope_19463: {
                                                                            l = 0 as ::core::ffi::c_int;
                                                                            while l < tno1 {
                                                                                'port_c_scope_19494: {
                                                                                    p = m * n + *MP.offset(Gc_AN as isize)
                                                                                        - 1 as ::core::ffi::c_int + l;
                                                                                    sum
                                                                                        += *InProd_BasisFunc.offset(p as isize)
                                                                                            * *(*(*CGlobals::QAO_coes.offset(spin as isize))
                                                                                                .offset(Gc_AN as isize))
                                                                                                .offset((tno1 * i + l) as isize);
                                                                                }
                                                                                l += 1;
                                                                            }
                                                                        }
                                                                        q = m * TNum_CWFs
                                                                            + *MP2.offset(
                                                                                Gc_AN as isize,
                                                                            )
                                                                            + i;
                                                                        *InProd
                                                                            .offset(q as isize) =
                                                                            sum;
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        Mc_AN += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                }
                            } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                                'port_c_scope_19144: {
                                    'port_c_scope_19145: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m <= mmax - mmin {
                                            'port_c_scope_19149: {
                                                'port_c_scope_19150: {
                                                    gidx = 0 as ::core::ffi::c_int;
                                                    while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                                        'port_c_scope_19154: {
                                                            MP3 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                            .offset(gidx as isize)
                                                                            as size_t,
                                                                    ),
                                                            )
                                                                as *mut ::core::ffi::c_int;
                                                            k = 0 as ::core::ffi::c_int;
                                                            'port_c_scope_19157: {
                                                                Lidx = 0 as ::core::ffi::c_int;
                                                                while Lidx
                                                                    < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                        .offset(gidx as isize)
                                                                {
                                                                    'port_c_scope_19344: {
                                                                        *MP3.offset(
                                                                            Lidx as isize,
                                                                        ) = k;
                                                                        GA_AN =
                                                                            *(*CGlobals::CWF_Grouped_Atoms
                                                                                .offset(
                                                                                    gidx as isize,
                                                                                ))
                                                                            .offset(Lidx as isize);
                                                                        wan1 = *CGlobals::WhatSpecies
                                                                            .offset(GA_AN as isize);
                                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                                            .offset(wan1 as isize);
                                                                        k += tno1;
                                                                    }
                                                                    Lidx += 1;
                                                                }
                                                            }
                                                            dim = k;
                                                            'port_c_scope_19159: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k
                                                                    < *CGlobals::Num_CWF_MOs_Group
                                                                        .offset(gidx as isize)
                                                                {
                                                                    'port_c_scope_19171: {
                                                                        sum = 0.0f64;
                                                                        'port_c_scope_19173: {
                                                                            Lidx = 0 as ::core::ffi::c_int;
                                                                            while Lidx
                                                                                < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                                                            {
                                                                                'port_c_scope_19205: {
                                                                                    i0 = *MP3.offset(Lidx as isize);
                                                                                    GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                                                                        .offset(Lidx as isize);
                                                                                    wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                                                    'port_c_scope_19210: {
                                                                                        i = 0 as ::core::ffi::c_int;
                                                                                        while i < tno1 {
                                                                                            'port_c_scope_19214: {
                                                                                                p = m * n + *MP.offset(GA_AN as isize)
                                                                                                    - 1 as ::core::ffi::c_int + i;
                                                                                                sum
                                                                                                    += *InProd_BasisFunc.offset(p as isize)
                                                                                                        * *(*(*CGlobals::CWF_Guiding_MOs.offset(gidx as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset((i0 + i) as isize);
                                                                                            }
                                                                                            i += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                Lidx += 1;
                                                                            }
                                                                        }
                                                                        q = m * TNum_CWFs
                                                                            + *MP2.offset(
                                                                                gidx as isize,
                                                                            )
                                                                            + k;
                                                                        *InProd
                                                                            .offset(q as isize) =
                                                                            sum;
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            free(MP3 as *mut ::core::ffi::c_void);
                                                        }
                                                        gidx += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                }
                            }
                            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_19090: {
                                    MPI_Allreduce(
                                        MPI_IN_PLACE,
                                        InProd.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        (mmax - mmin + 1 as ::core::ffi::c_int) * TNum_CWFs,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        &raw mut CGlobals::ompi_mpi_op_sum
                                            as *mut ::core::ffi::c_void
                                            as MPI_Op,
                                        CGlobals::mpi_comm_level1,
                                    );
                                }
                            }
                            if myworld1 == spin && numprocs0 != 1 as ::core::ffi::c_int
                                || numprocs0 == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_18917: {
                                    'port_c_scope_18918: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::na_rows_CWF3 {
                                            'port_c_scope_18922: {
                                                m1 = CGlobals::np_rows_CWF3
                                                    * CGlobals::nblk_CWF3
                                                    * (i / CGlobals::nblk_CWF3)
                                                    + i % CGlobals::nblk_CWF3
                                                    + (CGlobals::np_rows_CWF3
                                                        + CGlobals::my_prow_CWF3)
                                                        % CGlobals::np_rows_CWF3
                                                        * CGlobals::nblk_CWF3
                                                    + 1 as ::core::ffi::c_int;
                                                if mmin <= m1 && m1 <= mmax {
                                                    'port_c_scope_18926: {
                                                        m = m1 - mmin;
                                                        'port_c_scope_18928: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < CGlobals::na_cols_CWF3 {
                                                                'port_c_scope_18932: {
                                                                    jg = CGlobals::np_cols_CWF3
                                                                        * CGlobals::nblk_CWF3
                                                                        * (j / CGlobals::nblk_CWF3)
                                                                        + j % CGlobals::nblk_CWF3
                                                                        + (CGlobals::np_cols_CWF3
                                                                            + CGlobals::my_pcol_CWF3)
                                                                            % CGlobals::np_cols_CWF3
                                                                            * CGlobals::nblk_CWF3;
                                                                    p = m * TNum_CWFs + jg;
                                                                    *Cs.offset(
                                                                        (j * CGlobals::na_rows_CWF3
                                                                            + i)
                                                                            as isize,
                                                                    ) = *InProd.offset(p as isize);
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
                            }
                        }
                    }
                }
                ID += 1;
            }
        }
        if numprocs0 == 1 as ::core::ffi::c_int {
            sp = spin;
        } else {
            sp = myworld1;
        }
        out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
        in0 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize];
        in1 = CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize];
        out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
        b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
        b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
        e0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize] + CGlobals::ChemP;
        e1 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize] + CGlobals::ChemP;
        'port_c_scope_11796: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_CWF3 {
                'port_c_scope_18636: {
                    m1 = CGlobals::np_rows_CWF3 * CGlobals::nblk_CWF3 * (i / CGlobals::nblk_CWF3)
                        + i % CGlobals::nblk_CWF3
                        + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                            % CGlobals::np_rows_CWF3
                            * CGlobals::nblk_CWF3
                        + 1 as ::core::ffi::c_int;
                    e = *(*ko.offset(sp as isize)).offset(m1 as isize);
                    if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_18670: {
                            weight = weight_CWF2(e, CGlobals::ChemP, in0, in1, out0, out1);
                        }
                    } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                        'port_c_scope_18673: {
                            weight = 1.0f64 / (exp(b0 * (e0 - e)) + 1.0f64)
                                * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                                + CGlobals::CWF_disentangling_smearing_bound;
                        }
                    }
                    'port_c_scope_18640: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::na_cols_CWF3 {
                            'port_c_scope_18644: {
                                *Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize) *= weight;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        if CGlobals::cwf2w90_output_flag != 0 {
            'port_c_scope_18548: {
                let mut fname_ProM: [::core::ffi::c_char; 500] = [0; 500];
                let mut fp_ProM: *mut FILE = ::core::ptr::null_mut::<FILE>();
                let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
                sprintf(
                    &raw mut fname_ProM as *mut ::core::ffi::c_char,
                    b"%s%s_evec/pm_%d_%d\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    sp,
                    0 as ::core::ffi::c_int,
                );
                Save_Projection_Matrix(
                    b"real\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    &raw mut fname_ProM as *mut ::core::ffi::c_char,
                    Cs,
                    &raw mut ctmp,
                    Full_EVec,
                    MinN,
                    MaxN,
                    TNum_CWFs,
                    CGlobals::nblk_CWF3,
                    CGlobals::na_rows_CWF3,
                    CGlobals::na_cols_CWF3,
                    CGlobals::np_rows_CWF3,
                    CGlobals::np_cols_CWF3,
                    CGlobals::my_prow_CWF3,
                    CGlobals::my_pcol_CWF3,
                    *MPI_CommWD1.offset(myworld1 as isize),
                );
            }
        }
        pdgesvd_(
            b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut MaxN,
            &raw mut TNum_CWFs,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
            sv,
            Ws,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
            Vs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF1 as *mut ::core::ffi::c_int,
            work,
            &raw mut lwork,
            &raw mut info,
        );
        if myid1 == 0 as ::core::ffi::c_int {
            'port_c_scope_18439: {
                'port_c_scope_18440: {
                    i = 0 as ::core::ffi::c_int;
                    while i < TNum_CWFs {
                        'port_c_scope_18444: {
                            dif = *sv.offset(i as isize) - 1.0f64;
                            CGlobals::DM_func += dif * dif;
                        }
                        i += 1;
                    }
                }
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1_CWF1,
            b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut MaxN,
            &raw mut TNum_CWFs,
            &raw mut TNum_CWFs,
            &raw mut alpha,
            Ws,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
            Vs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF1 as *mut ::core::ffi::c_int,
            &raw mut beta,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
        );
        'port_c_scope_11802: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_CWF3 {
                'port_c_scope_18285: {
                    ig = CGlobals::np_rows_CWF3 * CGlobals::nblk_CWF3 * (i / CGlobals::nblk_CWF3)
                        + i % CGlobals::nblk_CWF3
                        + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                            % CGlobals::np_rows_CWF3
                            * CGlobals::nblk_CWF3
                        + 1 as ::core::ffi::c_int;
                    'port_c_scope_18287: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::na_cols_CWF3 {
                            'port_c_scope_18291: {
                                x = *(*ko.offset(sp as isize)).offset(ig as isize);
                                *Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize) =
                                    x * *Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize);
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1_CWF1,
            b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut TNum_CWFs,
            &raw mut TNum_CWFs,
            &raw mut MaxN,
            &raw mut alpha,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
            &raw mut beta,
            Ws,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF1 as *mut ::core::ffi::c_int,
        );
        'port_c_scope_11805: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_CWF1 {
                'port_c_scope_18092: {
                    ig = CGlobals::np_rows_CWF1 * CGlobals::nblk_CWF1 * (i / CGlobals::nblk_CWF1)
                        + i % CGlobals::nblk_CWF1
                        + (CGlobals::np_rows_CWF1 + CGlobals::my_prow_CWF1)
                            % CGlobals::np_rows_CWF1
                            * CGlobals::nblk_CWF1;
                    if ig < TNum_CWFs {
                        'port_c_scope_18096: {
                            'port_c_scope_18097: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::na_cols_CWF1 {
                                    'port_c_scope_18101: {
                                        jg = CGlobals::np_cols_CWF1
                                            * CGlobals::nblk_CWF1
                                            * (j / CGlobals::nblk_CWF1)
                                            + j % CGlobals::nblk_CWF1
                                            + (CGlobals::np_cols_CWF1 + CGlobals::my_pcol_CWF1)
                                                % CGlobals::np_cols_CWF1
                                                * CGlobals::nblk_CWF1;
                                        if jg < TNum_CWFs {
                                            'port_c_scope_18105: {
                                                *(*Hop.offset(sp as isize))
                                                    .offset((jg * TNum_CWFs + ig) as isize) = *Ws
                                                    .offset(
                                                        (j * CGlobals::na_rows_CWF1 + i) as isize,
                                                    );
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
        Cblacs_barrier(
            CGlobals::ictxt1_CWF4,
            b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut TNum_CWFs,
            &raw mut MaxN,
            &raw mut alpha,
            EVs_PAO,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF4 as *mut ::core::ffi::c_int,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
            &raw mut beta,
            *WFs.offset(sp as isize),
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::desc_CWF2 as *mut ::core::ffi::c_int,
        );
        if CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int {
            'port_c_scope_17546: {
                'port_c_scope_17547: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::CWF_fileout_Num {
                        'port_c_scope_17696: {
                            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_17918: {
                                    Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    pnum = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                    idx = Gc_AN;
                                }
                            } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                                'port_c_scope_17921: {
                                    gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                    pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                    idx = gidx;
                                }
                            }
                            'port_c_scope_17698: {
                                p = 0 as ::core::ffi::c_int;
                                while p < pnum {
                                    'port_c_scope_17702: {
                                        q = *MP2.offset(idx as isize) + p;
                                        'port_c_scope_17704: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < n {
                                                *(*(*(*(*(*(*CGlobals::CWF_Coef
                                                    .offset(sp as isize))
                                                .offset(k as isize))
                                                .offset(p as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize) = 0.0f64;
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_17705: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols_CWF2 {
                                                'port_c_scope_17709: {
                                                    jg = CGlobals::np_cols_CWF2
                                                        * CGlobals::nblk_CWF2
                                                        * (j / CGlobals::nblk_CWF2)
                                                        + j % CGlobals::nblk_CWF2
                                                        + (CGlobals::np_cols_CWF2
                                                            + CGlobals::my_pcol_CWF2)
                                                            % CGlobals::np_cols_CWF2
                                                            * CGlobals::nblk_CWF2;
                                                    if q == jg {
                                                        'port_c_scope_17713: {
                                                            'port_c_scope_17714: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < CGlobals::na_rows_CWF2 {
                                                                    'port_c_scope_17718: {
                                                                        ig = CGlobals::np_rows_CWF2
                                                                            * CGlobals::nblk_CWF2
                                                                            * (i / CGlobals::nblk_CWF2)
                                                                            + i % CGlobals::nblk_CWF2
                                                                            + (CGlobals::np_rows_CWF2
                                                                                + CGlobals::my_prow_CWF2)
                                                                                % CGlobals::np_rows_CWF2
                                                                                * CGlobals::nblk_CWF2;
                                                                        *(*(*(*(*(*(*CGlobals::CWF_Coef.offset(sp as isize))
                                                                            .offset(k as isize))
                                                                            .offset(p as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(ig as isize) = *(*WFs.offset(sp as isize))
                                                                            .offset((j * CGlobals::na_rows_CWF2 + i) as isize);
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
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
                        k += 1;
                    }
                }
                'port_c_scope_17548: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::CWF_fileout_Num {
                        'port_c_scope_17552: {
                            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_17625: {
                                    Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    pnum = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                }
                            } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                                'port_c_scope_17628: {
                                    gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                    pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                }
                            }
                            'port_c_scope_17554: {
                                p = 0 as ::core::ffi::c_int;
                                while p < pnum {
                                    'port_c_scope_17558: {
                                        MPI_Allreduce(
                                            MPI_IN_PLACE,
                                            (*(*(*(*(*(*CGlobals::CWF_Coef.offset(sp as isize))
                                                .offset(k as isize))
                                            .offset(p as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            n,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            &raw mut CGlobals::ompi_mpi_op_sum
                                                as *mut ::core::ffi::c_void
                                                as MPI_Op,
                                            *MPI_CommWD1.offset(myworld1 as isize),
                                        );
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
        'port_c_scope_11809: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_CWF3 {
                'port_c_scope_17315: {
                    ig = CGlobals::np_rows_CWF3 * CGlobals::nblk_CWF3 * (i / CGlobals::nblk_CWF3)
                        + i % CGlobals::nblk_CWF3
                        + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                            % CGlobals::np_rows_CWF3
                            * CGlobals::nblk_CWF3
                        + 1 as ::core::ffi::c_int;
                    'port_c_scope_17317: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::na_cols_CWF3 {
                            'port_c_scope_17321: {
                                jg = CGlobals::np_cols_CWF3
                                    * CGlobals::nblk_CWF3
                                    * (j / CGlobals::nblk_CWF3)
                                    + j % CGlobals::nblk_CWF3
                                    + (CGlobals::np_cols_CWF3 + CGlobals::my_pcol_CWF3)
                                        % CGlobals::np_cols_CWF3
                                        * CGlobals::nblk_CWF3;
                                x = (*(*ko.offset(sp as isize)).offset(ig as isize)
                                    - CGlobals::ChemP)
                                    * CGlobals::Beta;
                                if x <= -max_x {
                                    x = -max_x;
                                }
                                if max_x <= x {
                                    x = max_x;
                                }
                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                                tmp = FermiF
                                    * *Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)
                                    * *Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize);
                                *(*CGlobals::CWF_Charge.offset(sp as isize)).offset(jg as isize) +=
                                    tmp;
                                *(*CGlobals::CWF_Energy.offset(sp as isize)).offset(jg as isize) +=
                                    tmp * *(*ko.offset(sp as isize)).offset(ig as isize);
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        MPI_Allreduce(
            MPI_IN_PLACE,
            (*CGlobals::CWF_Charge.offset(sp as isize)).offset(0 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
            TNum_CWFs,
            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
            *MPI_CommWD1.offset(myworld1 as isize),
        );
        MPI_Allreduce(
            MPI_IN_PLACE,
            (*CGlobals::CWF_Energy.offset(sp as isize)).offset(0 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
            TNum_CWFs,
            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
            *MPI_CommWD1.offset(myworld1 as isize),
        );
        if !(CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
    }
    if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 != 1 as ::core::ffi::c_int {
        'port_c_scope_16851: {
            MPI_Bcast(
                (*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                TNum_CWFs,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                (*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                TNum_CWFs,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                (*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                TNum_CWFs,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                (*CGlobals::CWF_Energy.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                TNum_CWFs,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                CGlobals::mpi_comm_level1,
            );
            if CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_16858: {
                    'port_c_scope_16859: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::CWF_fileout_Num {
                            'port_c_scope_16863: {
                                if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                    || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_16975: {
                                        Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        pnum = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                    }
                                } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                                    'port_c_scope_16978: {
                                        gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                        pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                    }
                                }
                                'port_c_scope_16865: {
                                    p = 0 as ::core::ffi::c_int;
                                    while p < pnum {
                                        'port_c_scope_16869: {
                                            MPI_Bcast(
                                                (*(*(*(*(*(*CGlobals::CWF_Coef
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(k as isize))
                                                .offset(p as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                n,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                *Comm_World_StartID1
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::mpi_comm_level1,
                                            );
                                            MPI_Bcast(
                                                (*(*(*(*(*(*CGlobals::CWF_Coef
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(k as isize))
                                                .offset(p as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                n,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                *Comm_World_StartID1
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                CGlobals::mpi_comm_level1,
                                            );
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
    Sum_Charges[0 as ::core::ffi::c_int as usize] = 0.0f64;
    Sum_Charges[1 as ::core::ffi::c_int as usize] = 0.0f64;
    Sum_Energies[0 as ::core::ffi::c_int as usize] = 0.0f64;
    Sum_Energies[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_11820: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_16770: {
                'port_c_scope_16771: {
                    i = 0 as ::core::ffi::c_int;
                    while i < TNum_CWFs {
                        'port_c_scope_16775: {
                            Sum_Charges[spin as usize] +=
                                *(*CGlobals::CWF_Charge.offset(spin as isize)).offset(i as isize);
                            Sum_Energies[spin as usize] +=
                                *(*CGlobals::CWF_Energy.offset(spin as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_16740: {
            Sum_Charges[1 as ::core::ffi::c_int as usize] =
                Sum_Charges[0 as ::core::ffi::c_int as usize];
            Sum_Energies[1 as ::core::ffi::c_int as usize] =
                Sum_Energies[0 as ::core::ffi::c_int as usize];
        }
    }
    MPI_Allreduce(
        MPI_IN_PLACE,
        &raw mut CGlobals::DM_func as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        CGlobals::DM_func = 2.0f64 * CGlobals::DM_func;
    }
    if myid0 == 0 as ::core::ffi::c_int {
        printf(
            b"DM_func=%15.12f  %15.12f per (CWF*spin)\n\0" as *const u8
                as *const ::core::ffi::c_char,
            CGlobals::DM_func,
            CGlobals::DM_func / (2 as ::core::ffi::c_int * TNum_CWFs) as ::core::ffi::c_double,
        );
    }
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_15292: {
            if myid0 == Host_ID {
                'port_c_scope_15988: {
                    let mut i0: ::core::ffi::c_int = 0;
                    let mut file_CWF_Charge: [::core::ffi::c_char; 500] = [0; 500];
                    let mut fp_CWF_Charge: *mut FILE = ::core::ptr::null_mut::<FILE>();
                    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
                    let mut sumP: [::core::ffi::c_double; 2] = [0.; 2];
                    let mut sumE: [::core::ffi::c_double; 2] = [0.; 2];
                    let mut TZ: ::core::ffi::c_double = 0.;
                    TZ = 0.0f64;
                    'port_c_scope_15995: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_16637: {
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                TZ += *CGlobals::Spe_Core_Charge.offset(wan1 as isize);
                            }
                            Gc_AN += 1;
                        }
                    }
                    sprintf(
                        &raw mut file_CWF_Charge as *mut ::core::ffi::c_char,
                        b"%s%s.CWF_Charge\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp_CWF_Charge = fopen(
                        &raw mut file_CWF_Charge as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp_CWF_Charge.is_null() {
                        'port_c_scope_15999: {
                            setvbuf(
                                fp_CWF_Charge,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                _IOFBF,
                                fp_bsize as size_t,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"              Populations evaluated by CWF                 \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"  DM_func. %15.12f  %15.12f per (CWF*spin)\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::DM_func,
                                CGlobals::DM_func
                                    / (2 as ::core::ffi::c_int * TNum_CWFs)
                                        as ::core::ffi::c_double,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"  Total spin moment (muB)  %12.9f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges[0 as ::core::ffi::c_int as usize]
                                    - Sum_Charges[1 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"                    Up spin      Down spin     Sum           Diff\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_16017: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_16353: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(Gc_AN as isize);
                                        sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        'port_c_scope_16358: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_16428: {
                                                    'port_c_scope_16429: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::CWF_Num_predefined
                                                            .offset(wan1 as isize)
                                                        {
                                                            'port_c_scope_16433: {
                                                                sumP[spin as usize] +=
                                                                    *(*CGlobals::CWF_Charge
                                                                        .offset(spin as isize))
                                                                    .offset((i0 + i) as isize);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                            'port_c_scope_16410: {
                                                sumP[1 as ::core::ffi::c_int as usize] =
                                                    sumP[0 as ::core::ffi::c_int as usize];
                                            }
                                        }
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"   %4d %4s     %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            sumP[0 as ::core::ffi::c_int as usize],
                                            sumP[1 as ::core::ffi::c_int as usize],
                                            sumP[0 as ::core::ffi::c_int as usize]
                                                + sumP[1 as ::core::ffi::c_int as usize],
                                            sumP[0 as ::core::ffi::c_int as usize]
                                                - sumP[1 as ::core::ffi::c_int as usize],
                                        );
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b" Sum of populations evaluated by CWF\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"     up   =%12.5f  down          =%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges[0 as ::core::ffi::c_int as usize],
                                Sum_Charges[1 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"     total=%12.5f  ideal(neutral)=%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges[0 as ::core::ffi::c_int as usize]
                                    + Sum_Charges[1 as ::core::ffi::c_int as usize],
                                TZ,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\n  Decomposed populations evaluated by CWF\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_16023: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_16034: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(Gc_AN as isize);
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"\n %4d %4s          Up spin      Down spin     Sum           Diff\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                        );
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"  orbital index\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                            'port_c_scope_16044: {
                                                'port_c_scope_16153: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::CWF_Num_predefined
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_16157: {
                                                            fprintf(
                                                                fp_CWF_Charge,
                                                                b"      %2d         %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                i,
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                2.0f64
                                                                    * *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                0.0f64,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_16047: {
                                                'port_c_scope_16048: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::CWF_Num_predefined
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_16052: {
                                                            fprintf(
                                                                fp_CWF_Charge,
                                                                b"      %2d         %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                i,
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    - *(*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            fclose(fp_CWF_Charge);
                        }
                    } else {
                        'port_c_scope_16000: {
                            printf(
                                b"Failure of saving the CWF_Charge file.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
        'port_c_scope_15295: {
            if myid0 == Host_ID {
                'port_c_scope_15298: {
                    let mut i0: ::core::ffi::c_int = 0;
                    let mut file_CWF_Charge: [::core::ffi::c_char; 500] = [0; 500];
                    let mut fp_CWF_Charge: *mut FILE = ::core::ptr::null_mut::<FILE>();
                    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
                    let mut sumP: [::core::ffi::c_double; 2] = [0.; 2];
                    let mut sumE: [::core::ffi::c_double; 2] = [0.; 2];
                    let mut TZ: ::core::ffi::c_double = 0.;
                    TZ = 0.0f64;
                    'port_c_scope_15305: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_15949: {
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                TZ += *CGlobals::Spe_Core_Charge.offset(wan1 as isize);
                            }
                            Gc_AN += 1;
                        }
                    }
                    sprintf(
                        &raw mut file_CWF_Charge as *mut ::core::ffi::c_char,
                        b"%s%s.CWF_Charge\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp_CWF_Charge = fopen(
                        &raw mut file_CWF_Charge as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp_CWF_Charge.is_null() {
                        'port_c_scope_15309: {
                            setvbuf(
                                fp_CWF_Charge,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                _IOFBF,
                                fp_bsize as size_t,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"              Populations evaluated by CWF                 \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"***********************************************************\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"  DM_func. %15.12f  %15.12f per CWF\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::DM_func,
                                CGlobals::DM_func
                                    / (2 as ::core::ffi::c_int * TNum_CWFs)
                                        as ::core::ffi::c_double,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"  Total spin moment (muB)  %12.9f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges[0 as ::core::ffi::c_int as usize]
                                    - Sum_Charges[1 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"   Group            Up spin      Down spin     Sum           Diff\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_15328: {
                                gidx = 0 as ::core::ffi::c_int;
                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_15669: {
                                        i0 = *MP2.offset(gidx as isize);
                                        sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        'port_c_scope_15673: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_15739: {
                                                    'port_c_scope_15740: {
                                                        Lidx = 0 as ::core::ffi::c_int;
                                                        while Lidx
                                                            < *CGlobals::Num_CWF_MOs_Group
                                                                .offset(gidx as isize)
                                                        {
                                                            'port_c_scope_15744: {
                                                                sumP[spin as usize] +=
                                                                    *(*CGlobals::CWF_Charge
                                                                        .offset(spin as isize))
                                                                    .offset((i0 + Lidx) as isize);
                                                            }
                                                            Lidx += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                            'port_c_scope_15721: {
                                                sumP[1 as ::core::ffi::c_int as usize] =
                                                    sumP[0 as ::core::ffi::c_int as usize];
                                            }
                                        }
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"   %4d          %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            gidx + 1 as ::core::ffi::c_int,
                                            sumP[0 as ::core::ffi::c_int as usize],
                                            sumP[1 as ::core::ffi::c_int as usize],
                                            sumP[0 as ::core::ffi::c_int as usize]
                                                + sumP[1 as ::core::ffi::c_int as usize],
                                            sumP[0 as ::core::ffi::c_int as usize]
                                                - sumP[1 as ::core::ffi::c_int as usize],
                                        );
                                    }
                                    gidx += 1;
                                }
                            }
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b" Sum of populations evaluated by CWF\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"     up   =%12.5f  down          =%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges[0 as ::core::ffi::c_int as usize],
                                Sum_Charges[1 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"     total=%12.5f  ideal(neutral)=%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges[0 as ::core::ffi::c_int as usize]
                                    + Sum_Charges[1 as ::core::ffi::c_int as usize],
                                TZ,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\n  Orbitally decomposed populations evaluated by CWF\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_15334: {
                                gidx = 0 as ::core::ffi::c_int;
                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_15345: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(gidx as isize);
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"\n  Group %4d      Up spin      Down spin     Sum           Diff\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            gidx + 1 as ::core::ffi::c_int,
                                        );
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"  orbital index\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                        sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                            'port_c_scope_15355: {
                                                'port_c_scope_15468: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Num_CWF_MOs_Group
                                                        .offset(gidx as isize)
                                                    {
                                                        'port_c_scope_15472: {
                                                            fprintf(
                                                                fp_CWF_Charge,
                                                                b"      %2d         %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                i + 1 as ::core::ffi::c_int,
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                2.0f64
                                                                    * *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                0.0f64,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_15358: {
                                                'port_c_scope_15359: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Num_CWF_MOs_Group
                                                        .offset(gidx as isize)
                                                    {
                                                        'port_c_scope_15363: {
                                                            fprintf(
                                                                fp_CWF_Charge,
                                                                b"      %2d         %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                i + 1 as ::core::ffi::c_int,
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    + *(*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                                *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset((i0 + i) as isize)
                                                                    - *(*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((i0 + i) as isize),
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    gidx += 1;
                                }
                            }
                            fclose(fp_CWF_Charge);
                        }
                    } else {
                        'port_c_scope_15310: {
                            printf(
                                b"Failure of saving the CWF_Charge file.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    }
    'port_c_scope_11826: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_15236: {
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Hop.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    TNum_CWFs * TNum_CWFs,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if myid0 == Host_ID {
        'port_c_scope_14532: {
            int_data = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 6 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s.CWF.Hop\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_Hop = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_Hop.is_null() {
                fp_Hop_ok = 1 as ::core::ffi::c_int;
            }
            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
            {
                'port_c_scope_15151: {
                    *int_data.offset(0 as ::core::ffi::c_int as isize) = CGlobals::atomnum;
                }
            } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                'port_c_scope_15154: {
                    *int_data.offset(0 as ::core::ffi::c_int as isize) =
                        CGlobals::Num_CWF_Grouped_Atoms;
                }
            }
            *int_data.offset(1 as ::core::ffi::c_int as isize) = CGlobals::SpinP_switch;
            *int_data.offset(2 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *int_data.offset(3 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *int_data.offset(4 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *int_data.offset(5 as ::core::ffi::c_int as isize) = TNum_CWFs;
            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
            {
                'port_c_scope_15037: {
                    'port_c_scope_15072: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_15076: {
                                wan1 = *CGlobals::WhatSpecies.offset(i as isize);
                                *int_data.offset((5 as ::core::ffi::c_int + i) as isize) =
                                    *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                            }
                            i += 1;
                        }
                    }
                }
            } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                'port_c_scope_15040: {
                    'port_c_scope_15041: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Num_CWF_Grouped_Atoms {
                            'port_c_scope_15045: {
                                *int_data.offset((6 as ::core::ffi::c_int + i) as isize) =
                                    *CGlobals::Num_CWF_MOs_Group.offset(i as isize);
                            }
                            i += 1;
                        }
                    }
                }
            }
            if fp_Hop_ok == 1 as ::core::ffi::c_int {
                'port_c_scope_14869: {
                    fwrite(
                        int_data.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        (*int_data.offset(0 as ::core::ffi::c_int as isize)
                            + 6 as ::core::ffi::c_int) as size_t,
                        fp_Hop,
                    );
                    let mut tvecs: [::core::ffi::c_double; 9] = [0.; 9];
                    tvecs[0 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
                    tvecs[1 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
                    tvecs[2 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
                    tvecs[3 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
                    tvecs[4 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
                    tvecs[5 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
                    tvecs[6 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
                    tvecs[7 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
                    tvecs[8 as ::core::ffi::c_int as usize] = CGlobals::tv
                        [3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
                    fwrite(
                        &raw mut tvecs as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        9 as size_t,
                        fp_Hop,
                    );
                }
            }
            'port_c_scope_14544: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_14570: {
                        if fp_Hop_ok == 1 as ::core::ffi::c_int {
                            'port_c_scope_14828: {
                                fwrite(
                                    (*Hop.offset(spin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    (TNum_CWFs * TNum_CWFs) as size_t,
                                    fp_Hop,
                                );
                            }
                        }
                        if myid0 == 0 as ::core::ffi::c_int && 0 as ::core::ffi::c_int != 0 {
                            'port_c_scope_14574: {
                                let mut GA: ::core::ffi::c_int = 0;
                                let mut GB: ::core::ffi::c_int = 0;
                                let mut wanA: ::core::ffi::c_int = 0;
                                let mut wanB: ::core::ffi::c_int = 0;
                                let mut p1: ::core::ffi::c_int = 0;
                                let mut p2: ::core::ffi::c_int = 0;
                                let mut dx: ::core::ffi::c_double = 0.;
                                let mut dy: ::core::ffi::c_double = 0.;
                                let mut dz: ::core::ffi::c_double = 0.;
                                let mut dis: ::core::ffi::c_double = 0.;
                                printf(
                                    b"Hopping integrals with distance\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                p1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_14579: {
                                    GA = 1 as ::core::ffi::c_int;
                                    while GA <= CGlobals::atomnum {
                                        'port_c_scope_14583: {
                                            wanA = *CGlobals::WhatSpecies.offset(GA as isize);
                                            p2 = 0 as ::core::ffi::c_int;
                                            'port_c_scope_14586: {
                                                GB = 1 as ::core::ffi::c_int;
                                                while GB <= CGlobals::atomnum {
                                                    'port_c_scope_14601: {
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(GB as isize);
                                                        dx = *(*CGlobals::Gxyz.offset(GB as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::Gxyz
                                                                .offset(GA as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                        dy = *(*CGlobals::Gxyz.offset(GB as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::Gxyz
                                                                .offset(GA as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                        dz = *(*CGlobals::Gxyz.offset(GB as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            )
                                                            - *(*CGlobals::Gxyz
                                                                .offset(GA as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                        dis = sqrt(dx * dx + dy * dy + dz * dz);
                                                        'port_c_scope_14607: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < *CGlobals::CWF_Num_predefined
                                                                .offset(wanA as isize)
                                                            {
                                                                'port_c_scope_14622: {
                                                                    'port_c_scope_14623: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j
                                                                            < *CGlobals::CWF_Num_predefined
                                                                                .offset(
                                                                                    wanB as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_14627: {
                                                                                printf(
                                                                                    b"%15.12f %15.12f\n\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    dis * BohrR,
                                                                                    *(*Hop.offset(spin as isize))
                                                                                        .offset(((p2 + j) * TNum_CWFs + (p1 + i)) as isize),
                                                                                );
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        p2 += *CGlobals::CWF_Num_predefined
                                                            .offset(wanB as isize);
                                                    }
                                                    GB += 1;
                                                }
                                            }
                                            p1 +=
                                                *CGlobals::CWF_Num_predefined.offset(wanA as isize);
                                        }
                                        GA += 1;
                                    }
                                }
                            }
                        }
                    }
                    spin += 1;
                }
            }
            free(int_data as *mut ::core::ffi::c_void);
            if fp_Hop_ok == 1 as ::core::ffi::c_int {
                fclose(fp_Hop);
            }
        }
    }
    if myid0 == 0 as ::core::ffi::c_int && CGlobals::CWF_Dis_vs_H == 1 as ::core::ffi::c_int {
        'port_c_scope_13724: {
            let mut GA: ::core::ffi::c_int = 0;
            let mut GB: ::core::ffi::c_int = 0;
            let mut wanA: ::core::ffi::c_int = 0;
            let mut wanB: ::core::ffi::c_int = 0;
            let mut p1: ::core::ffi::c_int = 0;
            let mut p2: ::core::ffi::c_int = 0;
            let mut gidx1: ::core::ffi::c_int = 0;
            let mut gidx2: ::core::ffi::c_int = 0;
            let mut Lidx1: ::core::ffi::c_int = 0;
            let mut Lidx2: ::core::ffi::c_int = 0;
            let mut dx: ::core::ffi::c_double = 0.;
            let mut dy: ::core::ffi::c_double = 0.;
            let mut dz: ::core::ffi::c_double = 0.;
            let mut dis: ::core::ffi::c_double = 0.;
            let mut xA: ::core::ffi::c_double = 0.;
            let mut yA: ::core::ffi::c_double = 0.;
            let mut zA: ::core::ffi::c_double = 0.;
            let mut xB: ::core::ffi::c_double = 0.;
            let mut yB: ::core::ffi::c_double = 0.;
            let mut zB: ::core::ffi::c_double = 0.;
            let mut fDis_vs_H: [::core::ffi::c_char; 500] = [0; 500];
            let mut fp_Dis_vs_H: *mut FILE = ::core::ptr::null_mut::<FILE>();
            sprintf(
                &raw mut fDis_vs_H as *mut ::core::ffi::c_char,
                b"%s%s.CWF.Dis_vs_H\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_Dis_vs_H = fopen(
                &raw mut fDis_vs_H as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_Dis_vs_H.is_null() {
                'port_c_scope_13732: {
                    fprintf(
                        fp_Dis_vs_H,
                        b"#\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_Dis_vs_H,
                        b"# spin, GA, GB, i, j, distance (Ang.), Hopping integral (eV)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_Dis_vs_H,
                        b"#\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_13756: {
                            'port_c_scope_14203: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                    'port_c_scope_14207: {
                                        p1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_14209: {
                                            GA = 1 as ::core::ffi::c_int;
                                            while GA <= CGlobals::atomnum {
                                                'port_c_scope_14213: {
                                                    wanA =
                                                        *CGlobals::WhatSpecies.offset(GA as isize);
                                                    p2 = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_14216: {
                                                        GB = 1 as ::core::ffi::c_int;
                                                        while GB <= CGlobals::atomnum {
                                                            'port_c_scope_14230: {
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(GB as isize);
                                                                dx = *(*CGlobals::Gxyz
                                                                    .offset(GB as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) - *(*CGlobals::Gxyz
                                                                    .offset(GA as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                dy = *(*CGlobals::Gxyz
                                                                    .offset(GB as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) - *(*CGlobals::Gxyz
                                                                    .offset(GA as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                dz = *(*CGlobals::Gxyz
                                                                    .offset(GB as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) - *(*CGlobals::Gxyz
                                                                    .offset(GA as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                dis = sqrt(
                                                                    dx * dx + dy * dy + dz * dz,
                                                                );
                                                                'port_c_scope_14236: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < *CGlobals::CWF_Num_predefined
                                                                        .offset(wanA as isize)
                                                                    {
                                                                        'port_c_scope_14250: {
                                                                            'port_c_scope_14251: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < *CGlobals::CWF_Num_predefined.offset(wanB as isize) {
                                                                                    'port_c_scope_14255: {
                                                                                        fprintf(
                                                                                            fp_Dis_vs_H,
                                                                                            b"%2d %2d %2d %2d %2d  %18.15f %18.15f\n\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            spin,
                                                                                            GA,
                                                                                            GB,
                                                                                            i,
                                                                                            j,
                                                                                            dis * BohrR,
                                                                                            *(*Hop.offset(spin as isize))
                                                                                                .offset(((p2 + j) * TNum_CWFs + (p1 + i)) as isize)
                                                                                                * eV2Hartree,
                                                                                        );
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                p2 += *CGlobals::CWF_Num_predefined
                                                                    .offset(wanB as isize);
                                                            }
                                                            GB += 1;
                                                        }
                                                    }
                                                    p1 += *CGlobals::CWF_Num_predefined
                                                        .offset(wanA as isize);
                                                }
                                                GA += 1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                        'port_c_scope_13759: {
                            'port_c_scope_13760: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                                    'port_c_scope_13764: {
                                        p1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_13766: {
                                            gidx1 = 0 as ::core::ffi::c_int;
                                            while gidx1 < CGlobals::Num_CWF_Grouped_Atoms {
                                                'port_c_scope_13770: {
                                                    xA = 0.0f64;
                                                    yA = 0.0f64;
                                                    zA = 0.0f64;
                                                    'port_c_scope_13774: {
                                                        Lidx1 = 0 as ::core::ffi::c_int;
                                                        while Lidx1
                                                            < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                .offset(gidx1 as isize)
                                                        {
                                                            'port_c_scope_14105: {
                                                                GA =
                                                                    *(*CGlobals::CWF_Grouped_Atoms
                                                                        .offset(gidx1 as isize))
                                                                    .offset(Lidx1 as isize);
                                                                xA += *(*CGlobals::Gxyz
                                                                    .offset(GA as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                yA += *(*CGlobals::Gxyz
                                                                    .offset(GA as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                zA += *(*CGlobals::Gxyz
                                                                    .offset(GA as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            }
                                                            Lidx1 += 1;
                                                        }
                                                    }
                                                    xA /= *CGlobals::CWF_Grouped_Atoms_EachNum
                                                        .offset(gidx1 as isize)
                                                        as ::core::ffi::c_double;
                                                    yA /= *CGlobals::CWF_Grouped_Atoms_EachNum
                                                        .offset(gidx1 as isize)
                                                        as ::core::ffi::c_double;
                                                    zA /= *CGlobals::CWF_Grouped_Atoms_EachNum
                                                        .offset(gidx1 as isize)
                                                        as ::core::ffi::c_double;
                                                    p2 = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_13779: {
                                                        gidx2 = 0 as ::core::ffi::c_int;
                                                        while gidx2
                                                            < CGlobals::Num_CWF_Grouped_Atoms
                                                        {
                                                            'port_c_scope_13794: {
                                                                xB = 0.0f64;
                                                                yB = 0.0f64;
                                                                zB = 0.0f64;
                                                                'port_c_scope_13798: {
                                                                    Lidx2 = 0 as ::core::ffi::c_int;
                                                                    while Lidx2
                                                                        < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                            .offset(gidx2 as isize)
                                                                    {
                                                                        'port_c_scope_13991: {
                                                                            GB = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx2 as isize))
                                                                                .offset(Lidx2 as isize);
                                                                            xB
                                                                                += *(*CGlobals::Gxyz.offset(GB as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                            yB
                                                                                += *(*CGlobals::Gxyz.offset(GB as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                            zB
                                                                                += *(*CGlobals::Gxyz.offset(GB as isize))
                                                                                    .offset(3 as ::core::ffi::c_int as isize);
                                                                        }
                                                                        Lidx2 += 1;
                                                                    }
                                                                }
                                                                xB /= *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                    .offset(gidx2 as isize)
                                                                    as ::core::ffi::c_double;
                                                                yB /= *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                    .offset(gidx2 as isize)
                                                                    as ::core::ffi::c_double;
                                                                zB /= *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                    .offset(gidx2 as isize)
                                                                    as ::core::ffi::c_double;
                                                                dx = xB - xA;
                                                                dy = yB - yA;
                                                                dz = zB - zA;
                                                                dis = sqrt(
                                                                    dx * dx + dy * dy + dz * dz,
                                                                );
                                                                'port_c_scope_13806: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < *CGlobals::Num_CWF_MOs_Group
                                                                        .offset(gidx1 as isize)
                                                                    {
                                                                        'port_c_scope_13821: {
                                                                            'port_c_scope_13822: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < *CGlobals::Num_CWF_MOs_Group.offset(gidx2 as isize) {
                                                                                    'port_c_scope_13826: {
                                                                                        fprintf(
                                                                                            fp_Dis_vs_H,
                                                                                            b"%2d %2d %2d %2d %2d  %18.15f %18.15f\n\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            spin,
                                                                                            gidx1 + 1 as ::core::ffi::c_int,
                                                                                            gidx2 + 1 as ::core::ffi::c_int,
                                                                                            i,
                                                                                            j,
                                                                                            dis * BohrR,
                                                                                            *(*Hop.offset(spin as isize))
                                                                                                .offset(((p2 + j) * TNum_CWFs + (p1 + i)) as isize)
                                                                                                * eV2Hartree,
                                                                                        );
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                p2 += *CGlobals::Num_CWF_MOs_Group
                                                                    .offset(gidx2 as isize);
                                                            }
                                                            gidx2 += 1;
                                                        }
                                                    }
                                                    p1 += *CGlobals::Num_CWF_MOs_Group
                                                        .offset(gidx1 as isize);
                                                }
                                                gidx1 += 1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                    }
                    fclose(fp_Dis_vs_H);
                }
            } else {
                'port_c_scope_13733: {
                    printf(
                        b"Could not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fDis_vs_H as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    'port_c_scope_11829: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_13699: {
                free(*Hop.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Hop as *mut ::core::ffi::c_void);
    free(TmpEVec1 as *mut ::core::ffi::c_void);
    free(MP2 as *mut ::core::ffi::c_void);
    free(InProd as *mut ::core::ffi::c_void);
    free(InProd_BasisFunc as *mut ::core::ffi::c_void);
    free(C2 as *mut ::core::ffi::c_void);
    'port_c_scope_11836: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_13630: {
                free(*S1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S1 as *mut ::core::ffi::c_void);
    free(sv as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
    Allocate_Free_Cluster_Col_CWF(
        2 as ::core::ffi::c_int,
        myworld1,
        MPI_CommWD1,
        n,
        MaxN,
        TNum_CWFs,
        &raw mut Cs,
        &raw mut Hs,
        &raw mut Vs,
        &raw mut Ws,
        &raw mut EVs_PAO,
        &raw mut WFs,
    );
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Allocate_Free_Cluster_Col_CWF(
    mut todo_flag: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut n: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut TNum_CWFs: ::core::ffi::c_int,
    mut Cs: *mut *mut ::core::ffi::c_double,
    mut Hs: *mut *mut ::core::ffi::c_double,
    mut Vs: *mut *mut ::core::ffi::c_double,
    mut Ws: *mut *mut ::core::ffi::c_double,
    mut EVs_PAO: *mut *mut ::core::ffi::c_double,
    mut WFs: *mut *mut *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_12067: {
            MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
            MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
            CGlobals::np_cols_CWF1 =
                sqrt(numprocs1 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs1 % CGlobals::np_cols_CWF1 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF1 -= 1;
                if !(CGlobals::np_cols_CWF1 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF1 = numprocs1 / CGlobals::np_cols_CWF1;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF1 > MaxN
                || nblk_m * CGlobals::np_cols_CWF1 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_13482: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk_CWF1 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow_CWF1 = myid1 / CGlobals::np_cols_CWF1;
            CGlobals::my_pcol_CWF1 = myid1 % CGlobals::np_cols_CWF1;
            CGlobals::na_rows_CWF1 = numroc_(
                &raw mut MaxN,
                &raw mut CGlobals::nblk_CWF1,
                &raw mut CGlobals::my_prow_CWF1,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows_CWF1,
            );
            CGlobals::na_cols_CWF1 = numroc_(
                &raw mut TNum_CWFs,
                &raw mut CGlobals::nblk_CWF1,
                &raw mut CGlobals::my_pcol_CWF1,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols_CWF1,
            );
            CGlobals::bhandle1_CWF1 = Csys2blacs_handle(*MPI_CommWD1.offset(myworld1 as isize));
            CGlobals::ictxt1_CWF1 = CGlobals::bhandle1_CWF1;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_CWF1,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows_CWF1,
                CGlobals::np_cols_CWF1,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_rows_CWF1 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max_CWF1 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF1 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF1 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            descinit_(
                &raw mut CGlobals::desc_CWF1 as *mut ::core::ffi::c_int,
                &raw mut TNum_CWFs,
                &raw mut TNum_CWFs,
                &raw mut CGlobals::nblk_CWF1,
                &raw mut CGlobals::nblk_CWF1,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_CWF1,
                &raw mut CGlobals::na_rows_CWF1,
                &raw mut info,
            );
            CGlobals::np_cols_CWF2 =
                sqrt(numprocs1 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs1 % CGlobals::np_cols_CWF2 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF2 -= 1;
                if !(CGlobals::np_cols_CWF2 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF2 = numprocs1 / CGlobals::np_cols_CWF2;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF2 > n
                || nblk_m * CGlobals::np_cols_CWF2 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_13214: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk_CWF2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::ictxt1_CWF2 = CGlobals::bhandle1_CWF1;
            CGlobals::my_prow_CWF2 = myid1 / CGlobals::np_cols_CWF2;
            CGlobals::my_pcol_CWF2 = myid1 % CGlobals::np_cols_CWF2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_CWF2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows_CWF2,
                CGlobals::np_cols_CWF2,
            );
            CGlobals::na_rows_CWF2 = numroc_(
                &raw mut n,
                &raw mut CGlobals::nblk_CWF2,
                &raw mut CGlobals::my_prow_CWF2,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows_CWF2,
            );
            CGlobals::na_cols_CWF2 = numroc_(
                &raw mut TNum_CWFs,
                &raw mut CGlobals::nblk_CWF2,
                &raw mut CGlobals::my_pcol_CWF2,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols_CWF2,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_rows_CWF2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max_CWF2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            descinit_(
                &raw mut CGlobals::desc_CWF2 as *mut ::core::ffi::c_int,
                &raw mut n,
                &raw mut TNum_CWFs,
                &raw mut CGlobals::nblk_CWF2,
                &raw mut CGlobals::nblk_CWF2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_CWF2,
                &raw mut CGlobals::na_rows_CWF2,
                &raw mut info,
            );
            CGlobals::desc_CWF2[1 as ::core::ffi::c_int as usize] =
                CGlobals::desc_CWF1[1 as ::core::ffi::c_int as usize];
            *WFs = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_12105: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_12967: {
                        let fresh2 = &raw mut *(*WFs).offset(spin as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::na_rows_max_CWF2 as size_t)
                                .wrapping_mul(CGlobals::na_cols_max_CWF2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
            CGlobals::np_cols_CWF3 =
                sqrt(numprocs1 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs1 % CGlobals::np_cols_CWF3 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF3 -= 1;
                if !(CGlobals::np_cols_CWF3 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF3 = numprocs1 / CGlobals::np_cols_CWF3;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF3 > MaxN
                || nblk_m * CGlobals::np_cols_CWF3 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_12896: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk_CWF3 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::ictxt1_CWF3 = CGlobals::bhandle1_CWF1;
            CGlobals::my_prow_CWF3 = myid1 / CGlobals::np_cols_CWF3;
            CGlobals::my_pcol_CWF3 = myid1 % CGlobals::np_cols_CWF3;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_CWF3,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows_CWF3,
                CGlobals::np_cols_CWF3,
            );
            CGlobals::na_rows_CWF3 = numroc_(
                &raw mut MaxN,
                &raw mut CGlobals::nblk_CWF3,
                &raw mut CGlobals::my_prow_CWF3,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows_CWF3,
            );
            CGlobals::na_cols_CWF3 = numroc_(
                &raw mut TNum_CWFs,
                &raw mut CGlobals::nblk_CWF3,
                &raw mut CGlobals::my_pcol_CWF3,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols_CWF3,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_rows_CWF3 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max_CWF3 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF3 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF3 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            descinit_(
                &raw mut CGlobals::desc_CWF3 as *mut ::core::ffi::c_int,
                &raw mut MaxN,
                &raw mut TNum_CWFs,
                &raw mut CGlobals::nblk_CWF3,
                &raw mut CGlobals::nblk_CWF3,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_CWF3,
                &raw mut CGlobals::na_rows_CWF3,
                &raw mut info,
            );
            CGlobals::desc_CWF3[1 as ::core::ffi::c_int as usize] =
                CGlobals::desc_CWF1[1 as ::core::ffi::c_int as usize];
            CGlobals::np_cols_CWF4 =
                sqrt(numprocs1 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs1 % CGlobals::np_cols_CWF4 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF4 -= 1;
                if !(CGlobals::np_cols_CWF4 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF4 = numprocs1 / CGlobals::np_cols_CWF4;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF4 > n || nblk_m * CGlobals::np_cols_CWF4 > MaxN)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_12628: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk_CWF4 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::ictxt1_CWF4 = CGlobals::bhandle1_CWF1;
            CGlobals::my_prow_CWF4 = myid1 / CGlobals::np_cols_CWF4;
            CGlobals::my_pcol_CWF4 = myid1 % CGlobals::np_cols_CWF4;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_CWF4,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows_CWF4,
                CGlobals::np_cols_CWF4,
            );
            CGlobals::na_rows_CWF4 = numroc_(
                &raw mut n,
                &raw mut CGlobals::nblk_CWF4,
                &raw mut CGlobals::my_prow_CWF4,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows_CWF4,
            );
            CGlobals::na_cols_CWF4 = numroc_(
                &raw mut MaxN,
                &raw mut CGlobals::nblk_CWF4,
                &raw mut CGlobals::my_pcol_CWF4,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols_CWF4,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_rows_CWF4 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max_CWF4 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF4 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF4 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            descinit_(
                &raw mut CGlobals::desc_CWF4 as *mut ::core::ffi::c_int,
                &raw mut n,
                &raw mut MaxN,
                &raw mut CGlobals::nblk_CWF4,
                &raw mut CGlobals::nblk_CWF4,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_CWF4,
                &raw mut CGlobals::na_rows_CWF4,
                &raw mut info,
            );
            CGlobals::desc_CWF4[1 as ::core::ffi::c_int as usize] =
                CGlobals::desc_CWF1[1 as ::core::ffi::c_int as usize];
            *Cs = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut ::core::ffi::c_double;
            *Hs = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut ::core::ffi::c_double;
            *Vs = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut ::core::ffi::c_double;
            *Ws = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut ::core::ffi::c_double;
            *EVs_PAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut ::core::ffi::c_double;
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_12153: {
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Cs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Hs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Vs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Ws  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF3 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF3 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: WFs \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF2 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: EVs_PAO\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_11916: {
            free(*Cs as *mut ::core::ffi::c_void);
            free(*Hs as *mut ::core::ffi::c_void);
            free(*Vs as *mut ::core::ffi::c_void);
            free(*Ws as *mut ::core::ffi::c_void);
            'port_c_scope_11921: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_12004: {
                        free(*(*WFs).offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(*WFs as *mut ::core::ffi::c_void);
            free(*EVs_PAO as *mut ::core::ffi::c_void);
            Cfree_blacs_system_handle(CGlobals::bhandle1_CWF1);
            Cblacs_gridexit(CGlobals::ictxt1_CWF1);
            Cfree_blacs_system_handle(CGlobals::bhandle1_CWF2);
            Cblacs_gridexit(CGlobals::ictxt1_CWF2);
            Cfree_blacs_system_handle(CGlobals::bhandle1_CWF3);
            Cblacs_gridexit(CGlobals::ictxt1_CWF3);
            Cfree_blacs_system_handle(CGlobals::bhandle1_CWF4);
            Cblacs_gridexit(CGlobals::ictxt1_CWF4);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Calc_Hybrid_AO_Col(
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut NumLNOs: ::core::ffi::c_int = 0;
    let mut DMS: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut EVal: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EVec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut F: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    DMS = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_28728: {
        p = 0 as ::core::ffi::c_int;
        while p < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_29824: {
                let fresh17 = &raw mut *DMS.offset(p as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_29826: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_29830: {
                            let fresh18 = &raw mut *(*DMS.offset(p as isize)).offset(spin as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    )
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_29832: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                    * CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                {
                                    *(*(*DMS.offset(p as isize)).offset(spin as isize))
                                        .offset(i as isize) = 0.0f64;
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            p += 1;
        }
    }
    EVal = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    EVec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_28731: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_29480: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                'port_c_scope_29484: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_29488: {
                            h_AN = 0 as ::core::ffi::c_int;
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                            let mut mul: ::core::ffi::c_int = 0;
                            let mut m: ::core::ffi::c_int = 0;
                            let mut l2: ::core::ffi::c_int = 0;
                            let mut mul2: ::core::ffi::c_int = 0;
                            let mut m2: ::core::ffi::c_int = 0;
                            if h_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_29496: {
                                    i = 0 as ::core::ffi::c_int;
                                    'port_c_scope_29498: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                            'port_c_scope_29502: {
                                                'port_c_scope_29503: {
                                                    mul = 0 as ::core::ffi::c_int;
                                                    while mul
                                                        < *(*CGlobals::Spe_Num_Basis
                                                            .offset(wan1 as isize))
                                                        .offset(l as isize)
                                                    {
                                                        'port_c_scope_29507: {
                                                            'port_c_scope_29508: {
                                                                m = 0 as ::core::ffi::c_int;
                                                                while m < 2 as ::core::ffi::c_int
                                                                    * l
                                                                    + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_29512: {
                                                                        if *(*(*CGlobals::CWF_Guiding_AO.offset(wan1 as isize))
                                                                            .offset(l as isize))
                                                                            .offset(mul as isize) == 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_29518: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                'port_c_scope_29520: {
                                                                                    l2 = 0 as ::core::ffi::c_int;
                                                                                    while l2 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                                                                        'port_c_scope_29524: {
                                                                                            'port_c_scope_29525: {
                                                                                                mul2 = 0 as ::core::ffi::c_int;
                                                                                                while mul2
                                                                                                    < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                                        .offset(l2 as isize)
                                                                                                {
                                                                                                    'port_c_scope_29529: {
                                                                                                        'port_c_scope_29530: {
                                                                                                            m2 = 0 as ::core::ffi::c_int;
                                                                                                            while m2
                                                                                                                < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                                            {
                                                                                                                'port_c_scope_29534: {
                                                                                                                    if *(*(*CGlobals::CWF_Guiding_AO.offset(wan1 as isize))
                                                                                                                        .offset(l2 as isize))
                                                                                                                        .offset(mul2 as isize) == 1 as ::core::ffi::c_int
                                                                                                                    {
                                                                                                                        'port_c_scope_29540: {
                                                                                                                            *(*(*DMS.offset(Mc_AN as isize)).offset(spin as isize))
                                                                                                                                .offset((tno1 * j + i) as isize) = -*(*(*(*(*CDM
                                                                                                                                .offset(spin as isize))
                                                                                                                                .offset(Mc_AN as isize))
                                                                                                                                .offset(h_AN as isize))
                                                                                                                                .offset(i as isize))
                                                                                                                                .offset(j as isize);
                                                                                                                        }
                                                                                                                    }
                                                                                                                    j += 1;
                                                                                                                }
                                                                                                                m2 += 1;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    mul2 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        l2 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        i += 1;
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
                            }
                        }
                        spin += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_28732: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_28832: {
                'port_c_scope_28833: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_28924: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            NumLNOs = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                            lapack_dsyevx(
                                tno1,
                                tno1,
                                *(*DMS.offset(Mc_AN as isize)).offset(spin as isize),
                                EVec,
                                EVal,
                            );
                            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int {
                                'port_c_scope_29230: {
                                    'port_c_scope_29346: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < NumLNOs {
                                            'port_c_scope_29350: {
                                                'port_c_scope_29351: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_29355: {
                                                            *(*(*CGlobals::QAO_coes
                                                                .offset(spin as isize))
                                                            .offset(Gc_AN as isize))
                                                            .offset((tno1 * j + i) as isize) =
                                                                *EVec.offset(
                                                                    (tno1 * j + i) as isize,
                                                                );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                            } else if CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int {
                                'port_c_scope_29233: {
                                    let mut mul: ::core::ffi::c_int = 0;
                                    let mut n0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                    let mut n1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                    'port_c_scope_29235: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                            'port_c_scope_29239: {
                                                'port_c_scope_29240: {
                                                    mul = 0 as ::core::ffi::c_int;
                                                    while mul
                                                        < *(*CGlobals::Spe_Num_Basis
                                                            .offset(wan1 as isize))
                                                        .offset(l as isize)
                                                    {
                                                        'port_c_scope_29244: {
                                                            'port_c_scope_29245: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < 2 as ::core::ffi::c_int
                                                                    * l
                                                                    + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_29249: {
                                                                        if *(*(*CGlobals::CWF_Guiding_AO.offset(wan1 as isize))
                                                                            .offset(l as isize))
                                                                            .offset(mul as isize) == 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_29257: {
                                                                                *(*(*CGlobals::QAO_coes.offset(spin as isize)).offset(Gc_AN as isize))
                                                                                    .offset((tno1 * n1 + n0) as isize) = 1.0f64;
                                                                                n1 += 1;
                                                                            }
                                                                        }
                                                                        n0 += 1;
                                                                    }
                                                                    j += 1;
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
                            }
                            'port_c_scope_28931: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NumLNOs {
                                    'port_c_scope_29193: {
                                        *(*(*CGlobals::LNAO1_pops.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(i as isize) = sqrt(fabs(*EVal.offset(i as isize)));
                                    }
                                    i += 1;
                                }
                            }
                            if 0 as ::core::ffi::c_int != 0 && myid == 0 as ::core::ffi::c_int {
                                'port_c_scope_28934: {
                                    printf(
                                        b"QQQ1 Mc_AN=%2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        Mc_AN,
                                    );
                                    'port_c_scope_28936: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_29134: {
                                                printf(
                                                    b"QQQ DMS Diago myid=%2d spin=%2d Mc_AN=%2d i=%2d LNAO1_pops=%15.11f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    myid,
                                                    spin,
                                                    Mc_AN,
                                                    i,
                                                    *(*(*CGlobals::LNAO1_pops.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(i as isize),
                                                );
                                                fflush(CGlobals::stdout);
                                            }
                                            i += 1;
                                        }
                                    }
                                    printf(
                                        b"WWW1 myid=%2d QAO_coes Mc_AN=%2d spin=%2d\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        myid,
                                        Mc_AN,
                                        spin,
                                    );
                                    fflush(CGlobals::stdout);
                                    'port_c_scope_28939: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_29046: {
                                                'port_c_scope_29047: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NumLNOs {
                                                        'port_c_scope_29063: {
                                                            printf(
                                                                b"%10.5f \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*CGlobals::QAO_coes
                                                                    .offset(spin as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset((tno1 * j + i) as isize),
                                                            );
                                                            fflush(CGlobals::stdout);
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                printf(
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                fflush(CGlobals::stdout);
                                            }
                                            i += 1;
                                        }
                                    }
                                    printf(
                                        b"Check orthogonalization\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    'port_c_scope_28941: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_28945: {
                                                'port_c_scope_28946: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno1 {
                                                        'port_c_scope_28962: {
                                                            sum = 0.0f64;
                                                            'port_c_scope_28964: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < tno1 {
                                                                    'port_c_scope_28978: {
                                                                        sum += *EVec.offset(
                                                                            (tno1 * i + k) as isize,
                                                                        ) * *EVec.offset(
                                                                            (tno1 * j + k) as isize,
                                                                        );
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            printf(
                                                                b"%10.5f \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                sum,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                printf(
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                fflush(CGlobals::stdout);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
                'port_c_scope_28834: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_28838: {
                            wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            NumLNOs = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                            MPI_Allreduce(
                                MPI_IN_PLACE,
                                (*(*CGlobals::QAO_coes.offset(spin as isize))
                                    .offset(Gc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                tno1 * NumLNOs,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                    as MPI_Op,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_28733: {
        p = 0 as ::core::ffi::c_int;
        while p < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_28776: {
                'port_c_scope_28777: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_28793: {
                            free(*(*DMS.offset(p as isize)).offset(spin as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(*DMS.offset(p as isize) as *mut ::core::ffi::c_void);
            }
            p += 1;
        }
    }
    free(DMS as *mut ::core::ffi::c_void);
    free(EVal as *mut ::core::ffi::c_void);
    free(EVec as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn Calc_MO_in_Bulk_Col(
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut gidx: ::core::ffi::c_int = 0;
    let mut Lidx: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut GC_AN: ::core::ffi::c_int = 0;
    let mut tnum: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Lidx1: ::core::ffi::c_int = 0;
    let mut Lidx2: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut h_AN3: ::core::ffi::c_int = 0;
    let mut h_AN2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut dim: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut wan3: ::core::ffi::c_int = 0;
    let mut tno3: ::core::ffi::c_int = 0;
    let mut RnC: ::core::ffi::c_int = 0;
    let mut il: ::core::ffi::c_int = 0;
    let mut jl: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut brow: ::core::ffi::c_int = 0;
    let mut bcol: ::core::ffi::c_int = 0;
    let mut prow: ::core::ffi::c_int = 0;
    let mut pcol: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut MP3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut RMI0: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Hmo: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut DMmo: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Smo: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut DMmo2: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut Hmo2: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut Smo2: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut DMS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut DMS2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut OLPgidx: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Hgidx: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut WI: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EVal: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EVec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut nblk_MIB: ::core::ffi::c_int = 0;
    let mut np_rows_MIB: ::core::ffi::c_int = 0;
    let mut np_cols_MIB: ::core::ffi::c_int = 0;
    let mut na_rows_MIB: ::core::ffi::c_int = 0;
    let mut na_cols_MIB: ::core::ffi::c_int = 0;
    let mut na_rows_max_MIB: ::core::ffi::c_int = 0;
    let mut na_cols_max_MIB: ::core::ffi::c_int = 0;
    let mut my_prow_MIB: ::core::ffi::c_int = 0;
    let mut my_pcol_MIB: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut bhandle1_MIB: ::core::ffi::c_int = 0;
    let mut ictxt1_MIB: ::core::ffi::c_int = 0;
    let mut desc_MIB: [::core::ffi::c_int; 9] = [0; 9];
    let mut file_CWF_MOs_info: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_MO_info: *mut FILE = ::core::ptr::null_mut::<FILE>();
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_28615: {
            sprintf(
                &raw mut file_CWF_MOs_info as *mut ::core::ffi::c_char,
                b"%s%s.CWF_MOs_info\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_MO_info = fopen(
                &raw mut file_CWF_MOs_info as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
        }
    }
    CGlobals::CWF_Guiding_MOs = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Num_CWF_Grouped_Atoms as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24117: {
        gidx = 0 as ::core::ffi::c_int;
        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
            'port_c_scope_24267: {
                MP3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_24270: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_28519: {
                            *MP3.offset(Lidx as isize) = k;
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            k += tno1;
                        }
                        Lidx += 1;
                    }
                }
                dim = k;
                tnum = 0 as ::core::ffi::c_int;
                'port_c_scope_24273: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_28409: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_28413: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_28417: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        tnum += tno1 * tno2;
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Lidx += 1;
                    }
                }
                DMS = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim as size_t)
                        .wrapping_mul(dim as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_24275: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim * dim {
                        *DMS.offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
                DMS2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim as size_t)
                        .wrapping_mul(dim as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_24277: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim * dim {
                        *DMS2.offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
                EVal = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim as size_t),
                ) as *mut ::core::ffi::c_double;
                EVec = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim as size_t)
                        .wrapping_mul(dim as size_t),
                ) as *mut ::core::ffi::c_double;
                WI = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim as size_t),
                ) as *mut ::core::ffi::c_double;
                OLPgidx = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_24282: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_28235: {
                            let fresh3 = &raw mut *OLPgidx.offset(i as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(dim as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_28237: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim {
                                    *(*OLPgidx.offset(i as isize)).offset(j as isize) = 0.0f64;
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Hgidx = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_24284: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_28172: {
                            let fresh4 = &raw mut *Hgidx.offset(i as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(dim as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_28174: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim {
                                    *(*Hgidx.offset(i as isize)).offset(j as isize) = 0.0f64;
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Smo = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(tnum as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_24286: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnum {
                        *Smo.offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
                DMmo = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(tnum as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_24288: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnum {
                        *DMmo.offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
                Hmo = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(tnum as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_24290: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnum {
                        *Hmo.offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
                Smo2 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t
                        ),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_24292: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_27860: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            let fresh5 = &raw mut *Smo2.offset(Lidx as isize);
                            *fresh5 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(GA_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_27865: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_27869: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        let fresh6 = &raw mut *(*Smo2.offset(Lidx as isize))
                                            .offset(h_AN as isize);
                                        *fresh6 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_27874: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_27878: {
                                                    let fresh7 = &raw mut *(*(*Smo2
                                                        .offset(Lidx as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh7 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_27880: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            *(*(*(*Smo2.offset(Lidx as isize))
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
                        Lidx += 1;
                    }
                }
                DMmo2 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t
                        ),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_24294: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_27638: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            let fresh8 = &raw mut *DMmo2.offset(Lidx as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(GA_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_27643: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_27647: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        let fresh9 = &raw mut *(*DMmo2.offset(Lidx as isize))
                                            .offset(h_AN as isize);
                                        *fresh9 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_27652: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_27656: {
                                                    let fresh10 = &raw mut *(*(*DMmo2
                                                        .offset(Lidx as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh10 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_27658: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            *(*(*(*DMmo2.offset(Lidx as isize))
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
                        Lidx += 1;
                    }
                }
                Hmo2 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t
                        ),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_24296: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_27416: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            let fresh11 = &raw mut *Hmo2.offset(Lidx as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(GA_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_27421: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_27425: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        let fresh12 = &raw mut *(*Hmo2.offset(Lidx as isize))
                                            .offset(h_AN as isize);
                                        *fresh12 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_27430: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_27434: {
                                                    let fresh13 = &raw mut *(*(*Hmo2
                                                        .offset(Lidx as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh13 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_27436: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            *(*(*(*Hmo2.offset(Lidx as isize))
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
                        Lidx += 1;
                    }
                }
                RMI0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_24298: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_27297: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            let fresh14 = &raw mut *RMI0.offset(Lidx as isize);
                            *fresh14 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(GA_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    )
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(GA_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                            'port_c_scope_27300: {
                                i = 0 as ::core::ffi::c_int;
                                while i
                                    < (*CGlobals::FNAN.offset(GA_AN as isize)
                                        + 1 as ::core::ffi::c_int)
                                        * (*CGlobals::FNAN.offset(GA_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                {
                                    *(*RMI0.offset(Lidx as isize)).offset(i as isize) =
                                        0 as ::core::ffi::c_int;
                                    i += 1;
                                }
                            }
                        }
                        Lidx += 1;
                    }
                }
                tnum = 0 as ::core::ffi::c_int;
                'port_c_scope_24300: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_26946: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_26951: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_26955: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        'port_c_scope_26959: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_26963: {
                                                    'port_c_scope_26964: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_26968: {
                                                                if *CGlobals::G2ID
                                                                    .offset(GA_AN as isize)
                                                                    == myid
                                                                    && (0 as ::core::ffi::c_int)
                                                                        < MA_AN
                                                                {
                                                                    'port_c_scope_26974: {
                                                                        *Smo.offset(
                                                                            tnum as isize,
                                                                        ) = *(*(*(*OLP0.offset(
                                                                            MA_AN as isize,
                                                                        ))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                                                            'port_c_scope_26978: {
                                                                                *DMmo.offset(tnum as isize) = *(*(*(*(*CDM
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                                *Hmo.offset(tnum as isize) = *(*(*(*(*Hks
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                            }
                                                                        } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                                                                            'port_c_scope_26981: {
                                                                                *DMmo.offset(tnum as isize) = 0.5f64
                                                                                    * (*(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize)
                                                                                        + *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(MA_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize));
                                                                                *Hmo.offset(tnum as isize) = 0.5f64
                                                                                    * (*(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize)
                                                                                        + *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(MA_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize));
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                tnum += 1;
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
                        Lidx += 1;
                    }
                }
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    Smo.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    DMmo.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    Hmo.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_24305: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_26649: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_26653: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_26657: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        'port_c_scope_26661: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_26665: {
                                                    'port_c_scope_26666: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_26670: {
                                                                *(*(*(*Smo2
                                                                    .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *Smo.offset(k as isize);
                                                                *(*(*(*DMmo2
                                                                    .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *DMmo.offset(k as isize);
                                                                *(*(*(*Hmo2
                                                                    .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *Hmo.offset(k as isize);
                                                                k += 1;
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
                        Lidx += 1;
                    }
                }
                free(DMmo as *mut ::core::ffi::c_void);
                free(Hmo as *mut ::core::ffi::c_void);
                free(Smo as *mut ::core::ffi::c_void);
                'port_c_scope_24309: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_26439: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                            if *CGlobals::G2ID.offset(GA_AN as isize) == myid
                                && (0 as ::core::ffi::c_int) < MA_AN
                            {
                                'port_c_scope_26444: {
                                    'port_c_scope_26505: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_26509: {
                                                'port_c_scope_26510: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_26514: {
                                                            *(*RMI0.offset(Lidx as isize))
                                                                .offset(
                                                                    (i * (*CGlobals::FNAN
                                                                        .offset(GA_AN as isize)
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + j)
                                                                        as isize,
                                                                ) = *(*(*CGlobals::RMI1
                                                                .offset(MA_AN as isize))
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
                            } else {
                                'port_c_scope_26445: {
                                    'port_c_scope_26446: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_26450: {
                                                'port_c_scope_26451: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_26455: {
                                                            *(*RMI0.offset(Lidx as isize))
                                                                .offset(
                                                                    (i * (*CGlobals::FNAN
                                                                        .offset(GA_AN as isize)
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + j)
                                                                        as isize,
                                                                ) = 0 as ::core::ffi::c_int;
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
                        Lidx += 1;
                    }
                }
                'port_c_scope_24310: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_26357: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            MPI_Allreduce(
                                MPI_IN_PLACE,
                                (*RMI0.offset(Lidx as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_int
                                    as *mut ::core::ffi::c_void,
                                (*CGlobals::FNAN.offset(GA_AN as isize) + 1 as ::core::ffi::c_int)
                                    * (*CGlobals::FNAN.offset(GA_AN as isize)
                                        + 1 as ::core::ffi::c_int),
                                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                    as MPI_Op,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        Lidx += 1;
                    }
                }
                'port_c_scope_24311: {
                    Lidx1 = 0 as ::core::ffi::c_int;
                    while Lidx1 < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_25936: {
                            i0 = *MP3.offset(Lidx1 as isize);
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx1 as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_25941: {
                                Lidx2 = 0 as ::core::ffi::c_int;
                                while Lidx2
                                    < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                {
                                    'port_c_scope_25945: {
                                        j0 = *MP3.offset(Lidx2 as isize);
                                        GB_AN = *(*CGlobals::CWF_Grouped_Atoms
                                            .offset(gidx as isize))
                                        .offset(Lidx2 as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        h_AN3 = -(1 as ::core::ffi::c_int);
                                        'port_c_scope_25951: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_26152: {
                                                    GC_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(h_AN as isize);
                                                    RnC = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                        .offset(h_AN as isize);
                                                    l1 = *(*CGlobals::atv_ijk.offset(RnC as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    l2 = *(*CGlobals::atv_ijk.offset(RnC as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    l3 = *(*CGlobals::atv_ijk.offset(RnC as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                    if GB_AN == GC_AN
                                                        && l1 == 0 as ::core::ffi::c_int
                                                        && l2 == 0 as ::core::ffi::c_int
                                                        && l3 == 0 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_26160: {
                                                            h_AN3 = h_AN;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        if 0 as ::core::ffi::c_int <= h_AN3 {
                                            'port_c_scope_25954: {
                                                'port_c_scope_25955: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_25959: {
                                                            GC_AN = *(*CGlobals::natn
                                                                .offset(GA_AN as isize))
                                                            .offset(h_AN as isize);
                                                            wan3 = *CGlobals::WhatSpecies
                                                                .offset(GC_AN as isize);
                                                            tno3 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan3 as isize);
                                                            h_AN2 = *(*RMI0.offset(Lidx1 as isize))
                                                                .offset(
                                                                    (h_AN3
                                                                        * (*CGlobals::FNAN.offset(
                                                                            GA_AN as isize,
                                                                        ) + 1
                                                                            as ::core::ffi::c_int)
                                                                        + h_AN)
                                                                        as isize,
                                                                );
                                                            if 0 as ::core::ffi::c_int <= h_AN2 {
                                                                'port_c_scope_25966: {
                                                                    'port_c_scope_25967: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_25971: {
                                                                                'port_c_scope_25972: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_25976: {
                                                                                            sum = 0.0f64;
                                                                                            'port_c_scope_25978: {
                                                                                                k = 0 as ::core::ffi::c_int;
                                                                                                while k < tno3 {
                                                                                                    'port_c_scope_26005: {
                                                                                                        sum
                                                                                                            += *(*(*(*DMmo2.offset(Lidx1 as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset(i as isize))
                                                                                                                .offset(k as isize)
                                                                                                                * *(*(*(*Smo2.offset(Lidx2 as isize))
                                                                                                                    .offset(h_AN2 as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(k as isize);
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            *DMS.offset(((j0 + j) * dim + (i0 + i)) as isize) += sum;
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
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    Lidx2 += 1;
                                }
                            }
                        }
                        Lidx1 += 1;
                    }
                }
                let mut alpha: ::core::ffi::c_double = -1.0f64;
                let mut beta: ::core::ffi::c_double = 0.0f64;
                dgemm_(
                    b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut dim,
                    &raw mut dim,
                    &raw mut dim,
                    &raw mut alpha,
                    DMS,
                    &raw mut dim,
                    DMS,
                    &raw mut dim,
                    &raw mut beta,
                    DMS2,
                    &raw mut dim,
                );
                lapack_dsyevx(dim, dim, DMS2, EVec, EVal);
                'port_c_scope_24315: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        *EVal.offset(i as isize) = sqrt(fabs(*EVal.offset(i as isize)));
                        i += 1;
                    }
                }
                'port_c_scope_24316: {
                    Lidx1 = 0 as ::core::ffi::c_int;
                    while Lidx1 < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_25266: {
                            i0 = *MP3.offset(Lidx1 as isize);
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx1 as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_25271: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_25275: {
                                        GC_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        RnC = *(*CGlobals::ncn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        l1 = *(*CGlobals::atv_ijk.offset(RnC as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                        l2 = *(*CGlobals::atv_ijk.offset(RnC as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                        l3 = *(*CGlobals::atv_ijk.offset(RnC as isize))
                                            .offset(3 as ::core::ffi::c_int as isize);
                                        if l1 == 0 as ::core::ffi::c_int
                                            && l2 == 0 as ::core::ffi::c_int
                                            && l3 == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_25283: {
                                                'port_c_scope_25284: {
                                                    Lidx2 = 0 as ::core::ffi::c_int;
                                                    while Lidx2
                                                        < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                            .offset(gidx as isize)
                                                    {
                                                        'port_c_scope_25288: {
                                                            j0 = *MP3.offset(Lidx2 as isize);
                                                            GB_AN = *(*CGlobals::CWF_Grouped_Atoms
                                                                .offset(gidx as isize))
                                                            .offset(Lidx2 as isize);
                                                            wan2 = *CGlobals::WhatSpecies
                                                                .offset(GB_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan2 as isize);
                                                            if GB_AN == GC_AN {
                                                                'port_c_scope_25295: {
                                                                    'port_c_scope_25296: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_25300: {
                                                                                'port_c_scope_25301: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_25305: {
                                                                                            *(*OLPgidx.offset((i0 + i) as isize))
                                                                                                .offset((j0 + j) as isize) = *(*(*(*Smo2
                                                                                                .offset(Lidx1 as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            *(*Hgidx.offset((i0 + i) as isize))
                                                                                                .offset((j0 + j) as isize) = *(*(*(*Hmo2
                                                                                                .offset(Lidx1 as isize))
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
                                                            }
                                                        }
                                                        Lidx2 += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Lidx1 += 1;
                    }
                }
                'port_c_scope_24317: {
                    p = 0 as ::core::ffi::c_int;
                    while p < dim {
                        'port_c_scope_25065: {
                            sum = 0.0f64;
                            'port_c_scope_25067: {
                                i = 0 as ::core::ffi::c_int;
                                while i < dim {
                                    'port_c_scope_25191: {
                                        'port_c_scope_25192: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < dim {
                                                'port_c_scope_25196: {
                                                    sum += *(*OLPgidx.offset(i as isize))
                                                        .offset(j as isize)
                                                        * *EVec.offset((dim * p + i) as isize)
                                                        * *EVec.offset((dim * p + j) as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            sum = 1.0f64 / sqrt(fabs(sum));
                            'port_c_scope_25069: {
                                i = 0 as ::core::ffi::c_int;
                                while i < dim {
                                    'port_c_scope_25152: {
                                        *EVec.offset((dim * p + i) as isize) *= sum;
                                    }
                                    i += 1;
                                }
                            }
                            sum = 0.0f64;
                            'port_c_scope_25071: {
                                i = 0 as ::core::ffi::c_int;
                                while i < dim {
                                    'port_c_scope_25085: {
                                        'port_c_scope_25086: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < dim {
                                                'port_c_scope_25090: {
                                                    sum += *(*Hgidx.offset(i as isize))
                                                        .offset(j as isize)
                                                        * *EVec.offset((dim * p + i) as isize)
                                                        * *EVec.offset((dim * p + j) as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            *WI.offset(p as isize) = sum;
                        }
                        p += 1;
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_24979: {
                        fprintf(
                            fp_MO_info,
                            b"# Group index=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            gidx + 1 as ::core::ffi::c_int,
                        );
                        fprintf(
                            fp_MO_info,
                            b"# 1st column: serial number\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_MO_info,
                            b"# 2nd column: on-site energy (eV) relative to chemical potential\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_MO_info,
                            b"# 3rd column: population\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        'port_c_scope_24984: {
                            p = 0 as ::core::ffi::c_int;
                            while p < dim {
                                'port_c_scope_24988: {
                                    fprintf(
                                        fp_MO_info,
                                        b"%2d %18.12f %18.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        p + 1 as ::core::ffi::c_int,
                                        (*WI.offset(p as isize) - CGlobals::ChemP) * eV2Hartree,
                                        *EVal.offset(p as isize),
                                    );
                                }
                                p += 1;
                            }
                        }
                    }
                }
                let fresh15 = &raw mut *CGlobals::CWF_Guiding_MOs.offset(gidx as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(*CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_24320: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                        'port_c_scope_24926: {
                            let fresh16 = &raw mut *(*CGlobals::CWF_Guiding_MOs
                                .offset(gidx as isize))
                            .offset(i as isize);
                            *fresh16 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(dim as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_24321: {
                    p = 0 as ::core::ffi::c_int;
                    while p < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                        'port_c_scope_24868: {
                            'port_c_scope_24869: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim {
                                    'port_c_scope_24873: {
                                        *(*(*CGlobals::CWF_Guiding_MOs.offset(gidx as isize))
                                            .offset(p as isize))
                                        .offset(j as isize) = *EVec.offset((dim * p + j) as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        p += 1;
                    }
                }
                free(WI as *mut ::core::ffi::c_void);
                free(DMS as *mut ::core::ffi::c_void);
                free(DMS2 as *mut ::core::ffi::c_void);
                free(EVal as *mut ::core::ffi::c_void);
                free(EVec as *mut ::core::ffi::c_void);
                'port_c_scope_24327: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_24810: {
                            free(*OLPgidx.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(OLPgidx as *mut ::core::ffi::c_void);
                'port_c_scope_24329: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_24780: {
                            free(*Hgidx.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(Hgidx as *mut ::core::ffi::c_void);
                'port_c_scope_24331: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_24746: {
                            free(*RMI0.offset(Lidx as isize) as *mut ::core::ffi::c_void);
                        }
                        Lidx += 1;
                    }
                }
                free(RMI0 as *mut ::core::ffi::c_void);
                free(MP3 as *mut ::core::ffi::c_void);
                'port_c_scope_24334: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_24610: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_24614: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_24629: {
                                        'port_c_scope_24630: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_24649: {
                                                    free(
                                                        *(*(*Smo2.offset(Lidx as isize))
                                                            .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(*(*Smo2.offset(Lidx as isize)).offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*Smo2.offset(Lidx as isize) as *mut ::core::ffi::c_void);
                        }
                        Lidx += 1;
                    }
                }
                free(Smo2 as *mut ::core::ffi::c_void);
                'port_c_scope_24336: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_24481: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_24485: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_24500: {
                                        'port_c_scope_24501: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_24520: {
                                                    free(
                                                        *(*(*DMmo2.offset(Lidx as isize))
                                                            .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(*(*DMmo2.offset(Lidx as isize)).offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*DMmo2.offset(Lidx as isize) as *mut ::core::ffi::c_void);
                        }
                        Lidx += 1;
                    }
                }
                free(DMmo2 as *mut ::core::ffi::c_void);
                'port_c_scope_24338: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_24350: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_24354: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_24369: {
                                        'port_c_scope_24370: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_24390: {
                                                    free(
                                                        *(*(*Hmo2.offset(Lidx as isize))
                                                            .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(*(*Hmo2.offset(Lidx as isize)).offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*Hmo2.offset(Lidx as isize) as *mut ::core::ffi::c_void);
                        }
                        Lidx += 1;
                    }
                }
                free(Hmo2 as *mut ::core::ffi::c_void);
            }
            gidx += 1;
        }
    }
    'port_c_scope_24118: {
        gidx = 0 as ::core::ffi::c_int;
        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
            'port_c_scope_24150: {
                dim = 0 as ::core::ffi::c_int;
                'port_c_scope_24152: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_24206: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            dim += *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                        }
                        Lidx += 1;
                    }
                }
                'port_c_scope_24153: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                        'port_c_scope_24157: {
                            MPI_Bcast(
                                (*(*CGlobals::CWF_Guiding_MOs.offset(gidx as isize))
                                    .offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                dim,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                Host_ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        i += 1;
                    }
                }
            }
            gidx += 1;
        }
    }
    if myid == Host_ID {
        fclose(fp_MO_info);
    }
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn AllocateArrays_Col_QAO() {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    CGlobals::QAO_coes = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_29995: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_30156: {
                let fresh19 = &raw mut *CGlobals::QAO_coes.offset(spin as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_30158: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_30162: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_30238: {
                                    wan1 = 0 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_30239: {
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                }
                            }
                            let fresh20 = &raw mut *(*CGlobals::QAO_coes.offset(spin as isize))
                                .offset(Gc_AN as isize);
                            *fresh20 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::Spe_Total_CNO.offset(wan1 as isize)
                                            * *CGlobals::CWF_Num_predefined.offset(wan1 as isize))
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_30165: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::Spe_Total_CNO.offset(wan1 as isize)
                                    * *CGlobals::CWF_Num_predefined.offset(wan1 as isize)
                                {
                                    'port_c_scope_30169: {
                                        *(*(*CGlobals::QAO_coes.offset(spin as isize))
                                            .offset(Gc_AN as isize))
                                        .offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    CGlobals::LNAO1_pops = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_29997: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_30001: {
                let fresh21 = &raw mut *CGlobals::LNAO1_pops.offset(spin as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_30003: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_30007: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_30071: {
                                    wan1 = 0 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_30072: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                }
                            }
                            let fresh22 = &raw mut *(*CGlobals::LNAO1_pops.offset(spin as isize))
                                .offset(Mc_AN as isize);
                            *fresh22 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        *CGlobals::CWF_Num_predefined.offset(wan1 as isize)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_30010: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::CWF_Num_predefined.offset(wan1 as isize) {
                                    'port_c_scope_30014: {
                                        *(*(*CGlobals::LNAO1_pops.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn FreeArrays_Col_QAO() {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    'port_c_scope_11410: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_11490: {
                'port_c_scope_11491: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_11506: {
                            free(
                                *(*CGlobals::QAO_coes.offset(spin as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::QAO_coes.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CGlobals::QAO_coes as *mut ::core::ffi::c_void);
    'port_c_scope_11412: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_11424: {
                'port_c_scope_11425: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_11441: {
                            free(
                                *(*CGlobals::LNAO1_pops.offset(spin as isize))
                                    .offset(Mc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Mc_AN += 1;
                    }
                }
                free(*CGlobals::LNAO1_pops.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CGlobals::LNAO1_pops as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn lapack_dsyevx(
    mut n0: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
    mut A: *mut ::core::ffi::c_double,
    mut Z: *mut ::core::ffi::c_double,
    mut EVal: *mut ::core::ffi::c_double,
) {
    let mut name: *mut ::core::ffi::c_char =
        b"lapack_dsyevx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"I\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut n: INTEGER = n0 as INTEGER;
    let mut LDA: INTEGER = n0 as INTEGER;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = LAPACK_ABSTOL;
    let mut M: INTEGER = 0;
    let mut LDZ: INTEGER = n;
    let mut LWORK: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut IFAIL: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    LWORK = (n as ::core::ffi::c_int * 8 as ::core::ffi::c_int) as INTEGER;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<INTEGER>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(5 as size_t),
    ) as *mut INTEGER;
    IFAIL = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(n as size_t))
        as *mut INTEGER;
    IL = 1 as ::core::ffi::c_int as INTEGER;
    IU = EVmax as INTEGER;
    dsyevx_(
        JOBZ,
        RANGE,
        UPLO,
        &raw mut n,
        A,
        &raw mut LDA,
        &raw mut VL,
        &raw mut VU,
        &raw mut IL,
        &raw mut IU,
        &raw mut ABSTOL,
        &raw mut M,
        EVal,
        Z,
        &raw mut LDZ,
        WORK,
        &raw mut LWORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    if INFO > 0 as ::core::ffi::c_int {
        'port_c_scope_25718: {
            printf(
                b"\n%s: error in dsyevx_, info=%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_25692: {
            printf(
                b"%s: info=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    free(IFAIL as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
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
        pub(super) static mut ompi_mpi_op_min: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_max: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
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
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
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
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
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
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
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
        pub(super) static mut GT: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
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
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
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
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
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
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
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
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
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
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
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
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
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
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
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
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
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
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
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
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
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
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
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
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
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
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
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
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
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
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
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
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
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
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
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
    pub(super) static mut NBLK: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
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
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow2: ::core::ffi::c_int;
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
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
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
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
    pub static mut DM_func: ::core::ffi::c_double = 0.;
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
pub struct ompi_request_t {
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
