// Original source: source/Cluster_DFT_NonCol_CWF.c.
// /**********************************************************************************
//   Cluster_DFT_NonCol_CWF.c:
//
//      Cluster_DFT_NonCol_CWF.c is a subroutine to calculate closest Wannier
//      functions to a given set of orbials in the cluster calculation
//      based on the non-collinear DFT.
//
//   Log of Cluster_DFT_NonCol.c:
//
//      29/May/2023  Released by T. Ozaki
//
// ***********************************************************************************/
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
    fn Hamiltonian_Cluster_NC_Hs2(
        rHs11: *mut ::core::ffi::c_double,
        rHs22: *mut ::core::ffi::c_double,
        rHs12: *mut ::core::ffi::c_double,
        iHs11: *mut ::core::ffi::c_double,
        iHs22: *mut ::core::ffi::c_double,
        iHs12: *mut ::core::ffi::c_double,
        Hs2: *mut dcomplex,
    );
    fn Overlap_Cluster_NC_Ss2(Ss: *mut ::core::ffi::c_double, Ss2: *mut dcomplex);
    fn weight_CWF2(
        e: ::core::ffi::c_double,
        ChemP: ::core::ffi::c_double,
        in0: ::core::ffi::c_double,
        in1: ::core::ffi::c_double,
        out0: ::core::ffi::c_double,
        out1: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn zheev_(
        JOBZ: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut dcomplex,
        LDA: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        WORK: *mut dcomplex,
        LWORK: *mut INTEGER,
        RWORK: *mut ::core::ffi::c_double,
        INFO: *mut INTEGER,
    );
    fn zgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        alpha: *mut dcomplex,
        A: *mut dcomplex,
        LDA: *mut ::core::ffi::c_int,
        B: *mut dcomplex,
        LDB: *mut ::core::ffi::c_int,
        beta: *mut dcomplex,
        C: *mut dcomplex,
        LDC: *mut ::core::ffi::c_int,
    );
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
    fn pzgesvd_(
        jobu: *mut ::core::ffi::c_char,
        jobvt: *mut ::core::ffi::c_char,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        ia: *mut ::core::ffi::c_int,
        ja: *mut ::core::ffi::c_int,
        desca: *mut ::core::ffi::c_int,
        s: *mut ::core::ffi::c_double,
        u: *mut dcomplex,
        iu: *mut ::core::ffi::c_int,
        ju: *mut ::core::ffi::c_int,
        descu: *mut ::core::ffi::c_int,
        vt: *mut dcomplex,
        ivt: *mut ::core::ffi::c_int,
        jvt: *mut ::core::ffi::c_int,
        descvt: *mut ::core::ffi::c_int,
        work: *mut dcomplex,
        lwork: *mut ::core::ffi::c_int,
        rwork: *mut ::core::ffi::c_double,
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
    fn Port_c(_: ::core::ffi::c_double, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_cadd(_: dcomplex, _: dcomplex) -> dcomplex;
    fn Port_cmul(_: dcomplex, _: dcomplex) -> dcomplex;
    fn Port_conj(_: dcomplex) -> dcomplex;
    fn Port_crmul(_: dcomplex, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_rcadd(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
    fn Port_rcmul(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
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
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_NonCol_CWF(
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ko: *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut Ss: *mut ::core::ffi::c_double,
    mut Cs: *mut ::core::ffi::c_double,
    mut rHs11: *mut ::core::ffi::c_double,
    mut rHs12: *mut ::core::ffi::c_double,
    mut rHs22: *mut ::core::ffi::c_double,
    mut iHs11: *mut ::core::ffi::c_double,
    mut iHs12: *mut ::core::ffi::c_double,
    mut iHs22: *mut ::core::ffi::c_double,
    mut Ss2: *mut dcomplex,
    mut Hs2: *mut dcomplex,
    mut Cs2: *mut dcomplex,
    mut DM1: *mut ::core::ffi::c_double,
    mut size_H1: ::core::ffi::c_int,
    mut EVec1: *mut dcomplex,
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
    let mut ii1: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut ki: ::core::ffi::c_int = 0;
    let mut kj: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut HOMO0: ::core::ffi::c_int = 0;
    let mut HOMO1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut bcast_flag: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut MinN: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut e: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut weight: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut my_sum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut FermiF2: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut diffF: ::core::ffi::c_double = 0.;
    let mut out0: ::core::ffi::c_double = 0.;
    let mut out1: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".EV\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ke: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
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
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut Re_alpha: ::core::ffi::c_double = 1.0f64;
    let mut Re_beta: ::core::ffi::c_double = 0.0f64;
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    let mut Full_EVec: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    CGlobals::DM_func = 0.0f64;
    'port_c_scope_11303: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 1 as ::core::ffi::c_int {
            'port_c_scope_31218: {
                'port_c_scope_31219: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNum_CWFs {
                        'port_c_scope_31223: {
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
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_31181: {
            printf(
                b"\n<Calculation of Closest Wannier Functions>\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_23730: {
            AllocateArrays_NonCol_QAO2();
            time1 = Calc_Hybrid_AO_NonCol(CntOLP, nh, CDM);
        }
    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
        'port_c_scope_23733: {
            time1 = Calc_MO_in_Bulk_NonCol(CGlobals::ParDM, CGlobals::iParDM);
        }
    }
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11311: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_23695: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = 2 as ::core::ffi::c_int * n;
    Num_Snd_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Num_Rcv_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    TZ = 0.0f64;
    'port_c_scope_11317: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_23602: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_23353: {
            'port_c_scope_23384: {
                i = n2;
                while 1 as ::core::ffi::c_int <= i {
                    e = *ko.offset(i as isize) - CGlobals::ChemP;
                    out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
                    if e < out1 {
                        break;
                    }
                    i -= 1;
                }
            }
            MaxN = i;
            'port_c_scope_23386: {
                i = 1 as ::core::ffi::c_int;
                while i <= n2 {
                    e = *ko.offset(i as isize) - CGlobals::ChemP;
                    out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
                    if out0 < e {
                        break;
                    }
                    i += 1;
                }
            }
            MinN = i;
            CGlobals::TNum_PAOs = n;
            CGlobals::TNum_PAOs2 = n2;
            CGlobals::Num_KS_states_CWF = MaxN - MinN + 1 as ::core::ffi::c_int;
            if myid == Host_ID {
                'port_c_scope_23466: {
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
                'port_c_scope_23432: {
                    if myid == Host_ID {
                        'port_c_scope_23444: {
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
                'port_c_scope_23395: {
                    if myid == Host_ID {
                        'port_c_scope_23409: {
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
        'port_c_scope_23356: {
            CGlobals::TNum_PAOs = n;
            CGlobals::TNum_PAOs2 = n2;
            MinN = 1 as ::core::ffi::c_int;
            MaxN = n2;
            CGlobals::Num_KS_states_CWF = MaxN;
        }
    }
    if numprocs <= MaxN {
        'port_c_scope_23204: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_23272: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_23294: {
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
            *ie2.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_23205: {
            'port_c_scope_23206: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_23240: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_23207: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_23211: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_11320: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_23178: {
                *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_11321: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows2 {
            'port_c_scope_23063: {
                ig = CGlobals::np_rows2 * CGlobals::nblk2 * (i / CGlobals::nblk2)
                    + i % CGlobals::nblk2
                    + (CGlobals::np_rows2 + CGlobals::my_prow2) % CGlobals::np_rows2
                        * CGlobals::nblk2
                    + 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_23066: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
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
                    *Num_Snd_EV.offset(ID0 as isize) += CGlobals::na_cols2;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11322: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_22944: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_22949: {
                        MPI_Isend(
                            Num_Snd_EV.offset(IDS as isize) as *mut ::core::ffi::c_int
                                as *const ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            IDS,
                            999 as ::core::ffi::c_int,
                            CGlobals::mpi_comm_level1,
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
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                        MPI_Wait(&raw mut request, &raw mut stat);
                    }
                } else {
                    'port_c_scope_22950: {
                        *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                    }
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
    Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
    'port_c_scope_11325: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_22888: {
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
            .wrapping_mul(Max_Num_Snd_EV as size_t)
            .wrapping_mul(2 as size_t),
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
            .wrapping_mul(Max_Num_Rcv_EV as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    if CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_22779: {
            Full_EVec = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(MaxN as size_t)
                    .wrapping_mul(n2 as size_t),
            ) as *mut dcomplex;
        }
    } else {
        'port_c_scope_22780: {
            Full_EVec =
                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(1 as size_t))
                    as *mut dcomplex;
        }
    }
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_22626: {
            PrintMemory(
                b"Cluster_DFT_NonCol: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_NonCol: Num_Ecv_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_NonCol: index_Snd_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_NonCol: index_Snd_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_NonCol: index_Rcv_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_NonCol: index_Rcv_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_NonCol: EVec_Snd\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize)
                    .wrapping_mul(2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_NonCol: EVec_Rcv\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize)
                    .wrapping_mul(2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    if CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_22593: {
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
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_22197: {
            Overlap_Cluster_Ss(CntOLP, Cs, MP, 0 as ::core::ffi::c_int);
            MPI_Comm_split(
                CGlobals::mpi_comm_level1,
                CGlobals::my_pcol,
                CGlobals::my_prow,
                &raw mut mpi_comm_rows,
            );
            MPI_Comm_split(
                CGlobals::mpi_comm_level1,
                CGlobals::my_prow,
                CGlobals::my_pcol,
                &raw mut mpi_comm_cols,
            );
            mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
            mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
            if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_22426: {
                    solve_evp_real_(
                        &raw mut n,
                        &raw mut n,
                        Cs,
                        &raw mut CGlobals::na_rows,
                        ko.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
                        Ss,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                    );
                }
            } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                'port_c_scope_22429: {
                    let mut mpiworld: ::core::ffi::c_int = 0;
                    mpiworld = MPI_Comm_c2f(CGlobals::mpi_comm_level1);
                    elpa_solve_evp_real_2stage_double_impl_(
                        &raw mut n,
                        &raw mut n,
                        Cs,
                        &raw mut CGlobals::na_rows,
                        ko.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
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
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_22384: {
                    'port_c_scope_22385: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= n {
                            'port_c_scope_22389: {
                                printf(
                                    b"  Eigenvalues of OLP  %2d  %18.15f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    l,
                                    *ko.offset(l as isize),
                                );
                            }
                            l += 1;
                        }
                    }
                }
            }
            'port_c_scope_22208: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_22338: {
                        if *ko.offset(l as isize) < 1.0e-10f64 {
                            *ko.offset(l as isize) = 1.0e-10f64;
                        }
                        *ko.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                    }
                    l += 1;
                }
            }
            'port_c_scope_22209: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows {
                    'port_c_scope_22239: {
                        'port_c_scope_22240: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols {
                                'port_c_scope_22244: {
                                    jg = CGlobals::np_cols * CGlobals::nblk * (j / CGlobals::nblk)
                                        + j % CGlobals::nblk
                                        + (CGlobals::np_cols + CGlobals::my_pcol)
                                            % CGlobals::np_cols
                                            * CGlobals::nblk
                                        + 1 as ::core::ffi::c_int;
                                    *Ss.offset((j * CGlobals::na_rows + i) as isize) = *Ss
                                        .offset((j * CGlobals::na_rows + i) as isize)
                                        * *ko.offset(jg as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            Overlap_Cluster_NC_Ss2(Ss, Ss2);
        }
    }
    Hamiltonian_Cluster_Hs(
        *nh.offset(0 as ::core::ffi::c_int as isize),
        rHs11,
        MP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    Hamiltonian_Cluster_Hs(
        *nh.offset(1 as ::core::ffi::c_int as isize),
        rHs22,
        MP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    Hamiltonian_Cluster_Hs(
        *nh.offset(2 as ::core::ffi::c_int as isize),
        rHs12,
        MP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    Hamiltonian_Cluster_Hs(
        *nh.offset(3 as ::core::ffi::c_int as isize),
        iHs12,
        MP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    Hamiltonian_Cluster_Hs(
        *ImNL.offset(0 as ::core::ffi::c_int as isize),
        iHs11,
        MP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    Hamiltonian_Cluster_Hs(
        *ImNL.offset(1 as ::core::ffi::c_int as isize),
        iHs22,
        MP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    Hamiltonian_Cluster_Hs(
        *ImNL.offset(2 as ::core::ffi::c_int as isize),
        Cs,
        MP,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    'port_c_scope_11347: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *iHs12.offset(i as isize) += *Cs.offset(i as isize);
            i += 1;
        }
    }
    'port_c_scope_11348: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *Cs.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        rHs11,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11351: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *rHs11.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        rHs11,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11354: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *Cs.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        rHs12,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11357: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *rHs12.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        rHs12,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11360: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *Cs.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        rHs22,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11363: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *rHs22.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        rHs22,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11366: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *Cs.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        iHs11,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11369: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *iHs11.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        iHs11,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11372: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *Cs.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        iHs12,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11375: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *iHs12.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        iHs12,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11378: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *Cs.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        iHs22,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11381: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *iHs22.offset(i as isize) = 0.0f64;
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
        &raw mut Re_alpha,
        Ss,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        &raw mut Re_beta,
        iHs22,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
    );
    Hamiltonian_Cluster_NC_Hs2(rHs11, rHs22, rHs12, iHs11, iHs22, iHs12, Hs2);
    MPI_Comm_split(
        CGlobals::mpi_comm_level1,
        CGlobals::my_pcol2,
        CGlobals::my_prow2,
        &raw mut mpi_comm_rows,
    );
    MPI_Comm_split(
        CGlobals::mpi_comm_level1,
        CGlobals::my_prow2,
        CGlobals::my_pcol2,
        &raw mut mpi_comm_cols,
    );
    mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
    mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
    if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_20965: {
            solve_evp_complex_(
                &raw mut n2,
                &raw mut MaxN,
                Hs2,
                &raw mut CGlobals::na_rows2,
                ko.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
                Cs2,
                &raw mut CGlobals::na_rows2,
                &raw mut CGlobals::nblk2,
                &raw mut mpi_comm_rows_int,
                &raw mut mpi_comm_cols_int,
            );
        }
    } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_20968: {
            let mut mpiworld: ::core::ffi::c_int = 0;
            mpiworld = MPI_Comm_c2f(CGlobals::mpi_comm_level1);
            elpa_solve_evp_complex_2stage_double_impl_(
                &raw mut n2,
                &raw mut MaxN,
                Hs2,
                &raw mut CGlobals::na_rows2,
                ko.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
                Cs2,
                &raw mut CGlobals::na_rows2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::na_cols2,
                &raw mut mpi_comm_rows_int,
                &raw mut mpi_comm_cols_int,
                &raw mut mpiworld,
            );
        }
    }
    MPI_Comm_free(&raw mut mpi_comm_rows);
    MPI_Comm_free(&raw mut mpi_comm_cols);
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_20918: {
            'port_c_scope_20919: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= MaxN {
                    'port_c_scope_20923: {
                        printf(
                            b"  Eigenvalues of Kohn-Sham %2d  %15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i1,
                            *ko.offset(i1 as isize),
                        );
                    }
                    i1 += 1;
                }
            }
        }
    }
    'port_c_scope_11397: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::na_rows2 * CGlobals::na_cols2 {
            'port_c_scope_20864: {
                (*Hs2.offset(k as isize)).r = 0.0f64;
                (*Hs2.offset(k as isize)).i = 0.0f64;
            }
            k += 1;
        }
    }
    Cblacs_barrier(
        CGlobals::ictxt1_2,
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pzgemm_(
        b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n2,
        &raw mut n2,
        &raw mut n2,
        &raw mut alpha,
        Cs2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC2 as *mut ::core::ffi::c_int,
        Ss2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS2 as *mut ::core::ffi::c_int,
        &raw mut beta,
        Hs2,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH2 as *mut ::core::ffi::c_int,
    );
    'port_c_scope_11400: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_20083: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_20087: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows2 {
                        'port_c_scope_20561: {
                            ig = CGlobals::np_rows2 * CGlobals::nblk2 * (i / CGlobals::nblk2)
                                + i % CGlobals::nblk2
                                + (CGlobals::np_rows2 + CGlobals::my_prow2) % CGlobals::np_rows2
                                    * CGlobals::nblk2
                                + 1 as ::core::ffi::c_int;
                            if *is2.offset(IDS as isize) <= ig && ig <= *ie2.offset(IDS as isize) {
                                'port_c_scope_20565: {
                                    'port_c_scope_20566: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::na_cols2 {
                                            'port_c_scope_20570: {
                                                jg = CGlobals::np_cols2
                                                    * CGlobals::nblk2
                                                    * (j / CGlobals::nblk2)
                                                    + j % CGlobals::nblk2
                                                    + (CGlobals::np_cols2 + CGlobals::my_pcol2)
                                                        % CGlobals::np_cols2
                                                        * CGlobals::nblk2
                                                    + 1 as ::core::ffi::c_int;
                                                *index_Snd_i.offset(k as isize) = ig;
                                                *index_Snd_j.offset(k as isize) = jg;
                                                *EVec_Snd.offset(
                                                    (2 as ::core::ffi::c_int * k) as isize,
                                                ) = (*Hs2
                                                    .offset((j * CGlobals::na_rows2 + i) as isize))
                                                .r;
                                                *EVec_Snd.offset(
                                                    (2 as ::core::ffi::c_int * k
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ) = (*Hs2
                                                    .offset((j * CGlobals::na_rows2 + i) as isize))
                                                .i;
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
                    'port_c_scope_20185: {
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20519: {
                                MPI_Isend(
                                    index_Snd_i as *const ::core::ffi::c_void,
                                    *Num_Snd_EV.offset(IDS as isize),
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    999 as ::core::ffi::c_int,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20483: {
                                MPI_Recv(
                                    index_Rcv_i as *mut ::core::ffi::c_void,
                                    *Num_Rcv_EV.offset(IDR as isize),
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    999 as ::core::ffi::c_int,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20466: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20430: {
                                MPI_Isend(
                                    index_Snd_j as *const ::core::ffi::c_void,
                                    *Num_Snd_EV.offset(IDS as isize),
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    999 as ::core::ffi::c_int,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20394: {
                                MPI_Recv(
                                    index_Rcv_j as *mut ::core::ffi::c_void,
                                    *Num_Rcv_EV.offset(IDR as isize),
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    999 as ::core::ffi::c_int,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20377: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20338: {
                                MPI_Isend(
                                    EVec_Snd as *const ::core::ffi::c_void,
                                    *Num_Snd_EV.offset(IDS as isize) * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    999 as ::core::ffi::c_int,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20299: {
                                MPI_Recv(
                                    EVec_Rcv as *mut ::core::ffi::c_void,
                                    *Num_Rcv_EV.offset(IDR as isize) * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    999 as ::core::ffi::c_int,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_20279: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                    }
                } else {
                    'port_c_scope_20186: {
                        'port_c_scope_20187: {
                            k = 0 as ::core::ffi::c_int;
                            while k < *Num_Snd_EV.offset(IDS as isize) {
                                'port_c_scope_20191: {
                                    *index_Rcv_i.offset(k as isize) =
                                        *index_Snd_i.offset(k as isize);
                                    *index_Rcv_j.offset(k as isize) =
                                        *index_Snd_j.offset(k as isize);
                                    *EVec_Rcv.offset((2 as ::core::ffi::c_int * k) as isize) =
                                        *EVec_Snd.offset((2 as ::core::ffi::c_int * k) as isize);
                                    *EVec_Rcv.offset(
                                        (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *EVec_Snd.offset(
                                        (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int)
                                            as isize,
                                    );
                                }
                                k += 1;
                            }
                        }
                    }
                }
                'port_c_scope_20089: {
                    k = 0 as ::core::ffi::c_int;
                    while k < *Num_Rcv_EV.offset(IDR as isize) {
                        'port_c_scope_20093: {
                            ig = *index_Rcv_i.offset(k as isize);
                            jg = *index_Rcv_j.offset(k as isize);
                            m = (ig - *is2.offset(myid as isize)) * n2 + jg
                                - 1 as ::core::ffi::c_int;
                            (*EVec1.offset(m as isize)).r =
                                *EVec_Rcv.offset((2 as ::core::ffi::c_int * k) as isize);
                            (*EVec1.offset(m as isize)).i = *EVec_Rcv.offset(
                                (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int) as isize,
                            );
                        }
                        k += 1;
                    }
                }
            }
            ID += 1;
        }
    }
    if CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_19975: {
            let mut fname_EVec: [::core::ffi::c_char; 500] = [0; 500];
            let mut tmp: ::core::ffi::c_double = 0.;
            sprintf(
                &raw mut fname_EVec as *mut ::core::ffi::c_char,
                b"%s%s_evec/evec_%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            Save_EVec_CWF2W90(
                b"comp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut fname_EVec as *mut ::core::ffi::c_char,
                &raw mut tmp,
                EVec1,
                Full_EVec,
                n2,
                MinN,
                MaxN,
                myid,
                numprocs,
                is2,
                ie2,
                CGlobals::mpi_comm_level1,
            );
            let mut fname_EVal: [::core::ffi::c_char; 500] = [0; 500];
            sprintf(
                &raw mut fname_EVal as *mut ::core::ffi::c_char,
                b"%s%s_evec/eval_%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            Save_EIGENVAL_CWF2W90(
                &raw mut fname_EVal as *mut ::core::ffi::c_char,
                ko,
                MinN,
                MaxN,
                myid,
            );
        }
    }
    time6 += Calc_CWF_Cluster_NonCol(
        myid, numprocs, size_H1, is2, ie2, MP, n2, MinN, MaxN, CntOLP, ko, EVec1, Full_EVec,
    );
    free(Full_EVec as *mut ::core::ffi::c_void);
    free(Num_Snd_EV as *mut ::core::ffi::c_void);
    free(Num_Rcv_EV as *mut ::core::ffi::c_void);
    free(index_Snd_i as *mut ::core::ffi::c_void);
    free(index_Snd_j as *mut ::core::ffi::c_void);
    free(EVec_Snd as *mut ::core::ffi::c_void);
    free(index_Rcv_i as *mut ::core::ffi::c_void);
    free(index_Rcv_j as *mut ::core::ffi::c_void);
    free(EVec_Rcv as *mut ::core::ffi::c_void);
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_11448: {
            FreeArrays_NonCol_QAO2();
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Calc_CWF_Cluster_NonCol(
    mut myid: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut MinN: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut EVec1: *mut dcomplex,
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
    let mut in0: ::core::ffi::c_double = 0.;
    let mut in1: ::core::ffi::c_double = 0.;
    let mut out0: ::core::ffi::c_double = 0.;
    let mut out1: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut weight: ::core::ffi::c_double = 0.;
    let mut dif: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut InProd: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut InProd_BasisFunc: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut S1: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut TmpEVec1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Hop: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Cs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Hs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Vs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Ws: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WFs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EVs_PAO: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut ctmp0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut rwork: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut num_zero_sv: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut rank: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut Sum_Charges: ::core::ffi::c_double = 0.;
    let mut Sum_Energies: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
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
        'port_c_scope_19822: {
            TNum_CWFs = 0 as ::core::ffi::c_int;
            'port_c_scope_19865: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_19869: {
                        *MP2.offset(Gc_AN as isize) = TNum_CWFs;
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        TNum_CWFs += 2 as ::core::ffi::c_int
                            * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                    }
                    Gc_AN += 1;
                }
            }
        }
    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
        'port_c_scope_19825: {
            TNum_CWFs = 0 as ::core::ffi::c_int;
            'port_c_scope_19827: {
                gidx = 0 as ::core::ffi::c_int;
                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                    'port_c_scope_19831: {
                        *MP2.offset(gidx as isize) = TNum_CWFs;
                        TNum_CWFs += *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                    }
                    gidx += 1;
                }
            }
        }
    }
    Allocate_Free_Cluster_NonCol_CWF(
        1 as ::core::ffi::c_int,
        n2,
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
    'port_c_scope_11690: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19741: {
                if EVec1_size
                    < n2 * (*ie2.offset(ID as isize) - *is2.offset(ID as isize)
                        + 1 as ::core::ffi::c_int)
                {
                    EVec1_size = n2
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
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Max_EVec1_size as size_t),
    ) as *mut dcomplex;
    InProd = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Max_EVec1_size as size_t),
    ) as *mut dcomplex;
    InProd_BasisFunc = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Max_EVec1_size as size_t),
    ) as *mut dcomplex;
    C2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    S1 = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11697: {
        i = 0 as ::core::ffi::c_int;
        while i < 2 as ::core::ffi::c_int * CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            let fresh0 = &raw mut *S1.offset(i as isize);
            *fresh0 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(2 as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut dcomplex;
            i += 1;
        }
    }
    Hop = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((TNum_CWFs * TNum_CWFs) as size_t),
    ) as *mut dcomplex;
    'port_c_scope_11699: {
        p = 0 as ::core::ffi::c_int;
        while p < TNum_CWFs * TNum_CWFs {
            *Hop.offset(p as isize) =
                Port_rcadd(0.0f64, Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)));
            p += 1;
        }
    }
    sv = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    rwork = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((1 as ::core::ffi::c_int + 4 as ::core::ffi::c_int * MaxN) as size_t),
    ) as *mut ::core::ffi::c_double;
    lwork = -(1 as ::core::ffi::c_int);
    pzgesvd_(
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
        &raw mut ctmp0,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    lwork = ctmp0.r as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    'port_c_scope_11706: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows_CWF4 * CGlobals::na_cols_CWF4 {
            'port_c_scope_19392: {
                *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Hs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Ws.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Vs.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_11707: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_17453: {
                if ID == myid {
                    'port_c_scope_19309: {
                        ID1 = myid;
                        num = n2
                            * (*ie2.offset(ID1 as isize) - *is2.offset(ID1 as isize)
                                + 1 as ::core::ffi::c_int);
                        mpi_info[0 as ::core::ffi::c_int as usize] = ID1;
                        mpi_info[1 as ::core::ffi::c_int as usize] = num;
                        mpi_info[2 as ::core::ffi::c_int as usize] = *is2.offset(ID1 as isize);
                        mpi_info[3 as ::core::ffi::c_int as usize] = *ie2.offset(ID1 as isize);
                    }
                }
                MPI_Bcast(
                    (&raw mut mpi_info as *mut ::core::ffi::c_int)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                    4 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
                ID1 = mpi_info[0 as ::core::ffi::c_int as usize];
                num = mpi_info[1 as ::core::ffi::c_int as usize];
                mmin = mpi_info[2 as ::core::ffi::c_int as usize];
                mmax = mpi_info[3 as ::core::ffi::c_int as usize];
                'port_c_scope_17460: {
                    p = 0 as ::core::ffi::c_int;
                    while p < Max_EVec1_size {
                        'port_c_scope_19206: {
                            *InProd.offset(p as isize) =
                                Port_rcadd(0.0f64, Port_crmul(Port_c(0.0f64, 1.0f64), 0.0f64));
                            *InProd_BasisFunc.offset(p as isize) =
                                Port_rcadd(0.0f64, Port_crmul(Port_c(0.0f64, 1.0f64), 0.0f64));
                        }
                        p += 1;
                    }
                }
                if num != 0 as ::core::ffi::c_int {
                    'port_c_scope_17463: {
                        if ID == myid {
                            'port_c_scope_19150: {
                                'port_c_scope_19151: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < num {
                                        'port_c_scope_19155: {
                                            *TmpEVec1.offset(i as isize) = Port_rcadd(
                                                (*EVec1.offset(i as isize)).r,
                                                Port_crmul(
                                                    Port_c(0.0f64, 1.0f64),
                                                    (*EVec1.offset(i as isize)).i,
                                                ),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                        MPI_Bcast(
                            TmpEVec1.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex
                                as *mut ::core::ffi::c_void,
                            num,
                            &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID,
                            CGlobals::mpi_comm_level1,
                        );
                        'port_c_scope_17466: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols_CWF4 {
                                'port_c_scope_18941: {
                                    m1 = CGlobals::np_cols_CWF4
                                        * CGlobals::nblk_CWF4
                                        * (j / CGlobals::nblk_CWF4)
                                        + j % CGlobals::nblk_CWF4
                                        + (CGlobals::np_cols_CWF4 + CGlobals::my_pcol_CWF4)
                                            % CGlobals::np_cols_CWF4
                                            * CGlobals::nblk_CWF4;
                                    if mmin - 1 as ::core::ffi::c_int <= m1
                                        && m1 <= mmax - 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_18945: {
                                            'port_c_scope_18946: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::na_rows_CWF4 {
                                                    'port_c_scope_18950: {
                                                        ig = CGlobals::np_rows_CWF4
                                                            * CGlobals::nblk_CWF4
                                                            * (i / CGlobals::nblk_CWF4)
                                                            + i % CGlobals::nblk_CWF4
                                                            + (CGlobals::np_rows_CWF4
                                                                + CGlobals::my_prow_CWF4)
                                                                % CGlobals::np_rows_CWF4
                                                                * CGlobals::nblk_CWF4;
                                                        (*EVs_PAO.offset(
                                                            (j * CGlobals::na_rows_CWF4 + i)
                                                                as isize,
                                                        ))
                                                        .r = (*TmpEVec1.offset(
                                                            ((m1 - mmin + 1 as ::core::ffi::c_int)
                                                                * n2
                                                                + ig)
                                                                as isize,
                                                        ))
                                                        .r;
                                                        (*EVs_PAO.offset(
                                                            (j * CGlobals::na_rows_CWF4 + i)
                                                                as isize,
                                                        ))
                                                        .i = (*TmpEVec1.offset(
                                                            ((m1 - mmin + 1 as ::core::ffi::c_int)
                                                                * n2
                                                                + ig)
                                                                as isize,
                                                        ))
                                                        .i;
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
                        'port_c_scope_17467: {
                            m = 0 as ::core::ffi::c_int;
                            while m <= mmax - mmin {
                                'port_c_scope_18526: {
                                    'port_c_scope_18527: {
                                        Mc_AN = 1 as ::core::ffi::c_int;
                                        while Mc_AN <= CGlobals::Matomnum {
                                            'port_c_scope_18531: {
                                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                'port_c_scope_18535: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_18539: {
                                                            csum1 = Port_rcadd(
                                                                0.0f64,
                                                                Port_crmul(
                                                                    Port_c(0.0f64, 1.0f64),
                                                                    0.0f64,
                                                                ),
                                                            );
                                                            csum2 = Port_rcadd(
                                                                0.0f64,
                                                                Port_crmul(
                                                                    Port_c(0.0f64, 1.0f64),
                                                                    0.0f64,
                                                                ),
                                                            );
                                                            'port_c_scope_18542: {
                                                                h_AN = 0 as ::core::ffi::c_int;
                                                                while h_AN
                                                                    <= *CGlobals::FNAN
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_18609: {
                                                                        Gh_AN = *(*CGlobals::natn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize);
                                                                        wan2 =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                                            .offset(wan2 as isize);
                                                                        'port_c_scope_18613: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_18731: {
                                                                                    m1 = m * n2 + *MP.offset(Gh_AN as isize)
                                                                                        - 1 as ::core::ffi::c_int + j;
                                                                                    *C2.offset(
                                                                                        j as isize,
                                                                                    ) = *TmpEVec1
                                                                                        .offset(
                                                                                        m1 as isize,
                                                                                    );
                                                                                    m1 = m * n2 + *MP.offset(Gh_AN as isize)
                                                                                        - 1 as ::core::ffi::c_int + j
                                                                                        + n2 / 2 as ::core::ffi::c_int;
                                                                                    *C2.offset((tno2 + j) as isize) = *TmpEVec1
                                                                                        .offset(m1 as isize);
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_18614: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_18618: {
                                                                                    csum1 = Port_cadd(
                                                                                        csum1,
                                                                                        Port_cmul(
                                                                                            Port_rcadd(
                                                                                                *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize),
                                                                                                Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                                            ),
                                                                                            *C2.offset(j as isize),
                                                                                        ),
                                                                                    );
                                                                                    csum2 = Port_cadd(
                                                                                        csum2,
                                                                                        Port_cmul(
                                                                                            Port_rcadd(
                                                                                                *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize),
                                                                                                Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                                            ),
                                                                                            *C2.offset((tno2 + j) as isize),
                                                                                        ),
                                                                                    );
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    h_AN += 1;
                                                                }
                                                            }
                                                            p = m * n2 + *MP.offset(Gc_AN as isize)
                                                                - 1 as ::core::ffi::c_int
                                                                + i;
                                                            *InProd_BasisFunc.offset(p as isize) =
                                                                csum1;
                                                            p = m * n2 + *MP.offset(Gc_AN as isize)
                                                                - 1 as ::core::ffi::c_int
                                                                + i
                                                                + n2 / 2 as ::core::ffi::c_int;
                                                            *InProd_BasisFunc.offset(p as isize) =
                                                                csum2;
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
                                as *mut dcomplex
                                as *mut ::core::ffi::c_void,
                            (mmax - mmin + 1 as ::core::ffi::c_int) * n2,
                            &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                as MPI_Op,
                            CGlobals::mpi_comm_level1,
                        );
                        if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                            || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_17704: {
                                'port_c_scope_18119: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m <= mmax - mmin {
                                        'port_c_scope_18123: {
                                            'port_c_scope_18124: {
                                                Mc_AN = 1 as ::core::ffi::c_int;
                                                while Mc_AN <= CGlobals::Matomnum {
                                                    'port_c_scope_18128: {
                                                        Gc_AN =
                                                            *CGlobals::M2G.offset(Mc_AN as isize);
                                                        wan1 = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(wan1 as isize);
                                                        NumCWFs = *CGlobals::CWF_Num_predefined
                                                            .offset(wan1 as isize);
                                                        'port_c_scope_18133: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < 2 as ::core::ffi::c_int
                                                                * NumCWFs
                                                            {
                                                                'port_c_scope_18137: {
                                                                    csum1 = Port_rcadd(
                                                                        0.0f64,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            0.0f64,
                                                                        ),
                                                                    );
                                                                    csum2 = Port_rcadd(
                                                                        0.0f64,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            0.0f64,
                                                                        ),
                                                                    );
                                                                    'port_c_scope_18140: {
                                                                        l = 0 as ::core::ffi::c_int;
                                                                        while l < tno1 {
                                                                            'port_c_scope_18176: {
                                                                                p = m * n2 + *MP.offset(Gc_AN as isize)
                                                                                    - 1 as ::core::ffi::c_int + l;
                                                                                ctmp = Port_rcadd(
                                                                                    (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize))
                                                                                        .offset((2 as ::core::ffi::c_int * tno1 * i + l) as isize))
                                                                                        .r,
                                                                                    Port_crmul(
                                                                                        Port_c(0.0f64, 1.0f64),
                                                                                        (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize))
                                                                                            .offset((2 as ::core::ffi::c_int * tno1 * i + l) as isize))
                                                                                            .i,
                                                                                    ),
                                                                                );
                                                                                csum1 = Port_cadd(
                                                                                    csum1,
                                                                                    Port_cmul(*InProd_BasisFunc.offset(p as isize), ctmp),
                                                                                );
                                                                                p = m * n2 + *MP.offset(Gc_AN as isize)
                                                                                    - 1 as ::core::ffi::c_int + l
                                                                                    + n2 / 2 as ::core::ffi::c_int;
                                                                                ctmp = Port_rcadd(
                                                                                    (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize))
                                                                                        .offset(
                                                                                            (2 as ::core::ffi::c_int * tno1 * i + l + tno1) as isize,
                                                                                        ))
                                                                                        .r,
                                                                                    Port_crmul(
                                                                                        Port_c(0.0f64, 1.0f64),
                                                                                        (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize))
                                                                                            .offset(
                                                                                                (2 as ::core::ffi::c_int * tno1 * i + l + tno1) as isize,
                                                                                            ))
                                                                                            .i,
                                                                                    ),
                                                                                );
                                                                                csum2 = Port_cadd(
                                                                                    csum2,
                                                                                    Port_cmul(*InProd_BasisFunc.offset(p as isize), ctmp),
                                                                                );
                                                                            }
                                                                            l += 1;
                                                                        }
                                                                    }
                                                                    q = m * TNum_CWFs
                                                                        + *MP2
                                                                            .offset(Gc_AN as isize)
                                                                        + i;
                                                                    *InProd.offset(q as isize) =
                                                                        Port_cadd(csum1, csum2);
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
                            'port_c_scope_17707: {
                                'port_c_scope_17708: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m <= mmax - mmin {
                                        'port_c_scope_17712: {
                                            'port_c_scope_17713: {
                                                gidx = 0 as ::core::ffi::c_int;
                                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                                    'port_c_scope_17717: {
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
                                                        'port_c_scope_17720: {
                                                            Lidx = 0 as ::core::ffi::c_int;
                                                            while Lidx
                                                                < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                    .offset(gidx as isize)
                                                            {
                                                                'port_c_scope_18020: {
                                                                    *MP3.offset(Lidx as isize) = k;
                                                                    GA_AN = *(*CGlobals::CWF_Grouped_Atoms
                                                                        .offset(gidx as isize))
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
                                                        'port_c_scope_17722: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k < *CGlobals::Num_CWF_MOs_Group
                                                                .offset(gidx as isize)
                                                            {
                                                                'port_c_scope_17734: {
                                                                    csum1 = Port_rcadd(
                                                                        0.0f64,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            0.0f64,
                                                                        ),
                                                                    );
                                                                    csum2 = Port_rcadd(
                                                                        0.0f64,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            0.0f64,
                                                                        ),
                                                                    );
                                                                    'port_c_scope_17737: {
                                                                        Lidx =
                                                                            0 as ::core::ffi::c_int;
                                                                        while Lidx
                                                                            < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                                                        {
                                                                            'port_c_scope_17781: {
                                                                                i0 = *MP3.offset(Lidx as isize);
                                                                                GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                                                                    .offset(Lidx as isize);
                                                                                wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                                                tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                                                'port_c_scope_17786: {
                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                    while i < tno1 {
                                                                                        'port_c_scope_17790: {
                                                                                            p = m * n2 + *MP.offset(GA_AN as isize)
                                                                                                - 1 as ::core::ffi::c_int + i;
                                                                                            csum1 = Port_cadd(
                                                                                                csum1,
                                                                                                Port_cmul(
                                                                                                    *InProd_BasisFunc.offset(p as isize),
                                                                                                    *(*(*CGlobals::CWF_Guiding_MOs_NC.offset(gidx as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset((i0 + i) as isize),
                                                                                                ),
                                                                                            );
                                                                                            p = m * n2 + *MP.offset(GA_AN as isize)
                                                                                                - 1 as ::core::ffi::c_int + i
                                                                                                + n2 / 2 as ::core::ffi::c_int;
                                                                                            csum2 = Port_cadd(
                                                                                                csum2,
                                                                                                Port_cmul(
                                                                                                    *InProd_BasisFunc.offset(p as isize),
                                                                                                    *(*(*CGlobals::CWF_Guiding_MOs_NC.offset(gidx as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset((i0 + i + dim) as isize),
                                                                                                ),
                                                                                            );
                                                                                        }
                                                                                        i += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            Lidx += 1;
                                                                        }
                                                                    }
                                                                    q = m * TNum_CWFs
                                                                        + *MP2
                                                                            .offset(gidx as isize)
                                                                        + k;
                                                                    *InProd.offset(q as isize) =
                                                                        Port_cadd(csum1, csum2);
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
                            'port_c_scope_17653: {
                                MPI_Allreduce(
                                    MPI_IN_PLACE,
                                    InProd.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex
                                        as *mut ::core::ffi::c_void,
                                    (mmax - mmin + 1 as ::core::ffi::c_int) * TNum_CWFs,
                                    &raw mut CGlobals::ompi_mpi_c_double_complex
                                        as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                        as MPI_Op,
                                    CGlobals::mpi_comm_level1,
                                );
                            }
                        }
                        'port_c_scope_17471: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows_CWF3 {
                                'port_c_scope_17475: {
                                    m1 = CGlobals::np_rows_CWF3
                                        * CGlobals::nblk_CWF3
                                        * (i / CGlobals::nblk_CWF3)
                                        + i % CGlobals::nblk_CWF3
                                        + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                                            % CGlobals::np_rows_CWF3
                                            * CGlobals::nblk_CWF3
                                        + 1 as ::core::ffi::c_int;
                                    if mmin <= m1 && m1 <= mmax {
                                        'port_c_scope_17479: {
                                            m = m1 - mmin;
                                            'port_c_scope_17481: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::na_cols_CWF3 {
                                                    'port_c_scope_17485: {
                                                        jg = CGlobals::np_cols_CWF3
                                                            * CGlobals::nblk_CWF3
                                                            * (j / CGlobals::nblk_CWF3)
                                                            + j % CGlobals::nblk_CWF3
                                                            + (CGlobals::np_cols_CWF3
                                                                + CGlobals::my_pcol_CWF3)
                                                                % CGlobals::np_cols_CWF3
                                                                * CGlobals::nblk_CWF3;
                                                        p = m * TNum_CWFs + jg;
                                                        (*Cs.offset(
                                                            (j * CGlobals::na_rows_CWF3 + i)
                                                                as isize,
                                                        ))
                                                        .r = (*InProd.offset(p as isize)).r;
                                                        (*Cs.offset(
                                                            (j * CGlobals::na_rows_CWF3 + i)
                                                                as isize,
                                                        ))
                                                        .i = (*InProd.offset(p as isize)).i;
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
            ID += 1;
        }
    }
    out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
    in0 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize];
    in1 = CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize];
    out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
    b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
    b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
    e0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize] + CGlobals::ChemP;
    e1 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize] + CGlobals::ChemP;
    'port_c_scope_11716: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows_CWF3 {
            'port_c_scope_17194: {
                m1 = CGlobals::np_rows_CWF3 * CGlobals::nblk_CWF3 * (i / CGlobals::nblk_CWF3)
                    + i % CGlobals::nblk_CWF3
                    + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3) % CGlobals::np_rows_CWF3
                        * CGlobals::nblk_CWF3
                    + 1 as ::core::ffi::c_int;
                e = *ko.offset(m1 as isize);
                if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_17245: {
                        weight = weight_CWF2(e, CGlobals::ChemP, in0, in1, out0, out1);
                    }
                } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_17248: {
                        weight = 1.0f64 / (exp(b0 * (e0 - e)) + 1.0f64)
                            * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                            + CGlobals::CWF_disentangling_smearing_bound;
                    }
                }
                'port_c_scope_17198: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::na_cols_CWF3 {
                        'port_c_scope_17202: {
                            (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r *= weight;
                            (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).i *= weight;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_17112: {
            let mut fname_ProM: [::core::ffi::c_char; 500] = [0; 500];
            let mut fp_ProM: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut tmp: ::core::ffi::c_double = 0.;
            sprintf(
                &raw mut fname_ProM as *mut ::core::ffi::c_char,
                b"%s%s_evec/pm_%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                0 as ::core::ffi::c_int,
            );
            Save_Projection_Matrix(
                b"comp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut fname_ProM as *mut ::core::ffi::c_char,
                &raw mut tmp,
                Cs,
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
                CGlobals::mpi_comm_level1,
            );
        }
    }
    pzgesvd_(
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
        rwork,
        &raw mut info,
    );
    'port_c_scope_11719: {
        i = 0 as ::core::ffi::c_int;
        while i < TNum_CWFs {
            'port_c_scope_17008: {
                dif = *sv.offset(i as isize) - 1.0f64;
                CGlobals::DM_func += dif * dif;
            }
            i += 1;
        }
    }
    Cblacs_barrier(
        CGlobals::ictxt1_CWF1,
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pzgemm_(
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
    'port_c_scope_11722: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows_CWF3 {
            'port_c_scope_16825: {
                ig = CGlobals::np_rows_CWF3 * CGlobals::nblk_CWF3 * (i / CGlobals::nblk_CWF3)
                    + i % CGlobals::nblk_CWF3
                    + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3) % CGlobals::np_rows_CWF3
                        * CGlobals::nblk_CWF3
                    + 1 as ::core::ffi::c_int;
                'port_c_scope_16827: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::na_cols_CWF3 {
                        'port_c_scope_16831: {
                            (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r = *ko
                                .offset(ig as isize)
                                * (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r;
                            (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).i = *ko
                                .offset(ig as isize)
                                * (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).i;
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
    pzgemm_(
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
    'port_c_scope_11725: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows_CWF1 {
            'port_c_scope_16611: {
                ig = CGlobals::np_rows_CWF1 * CGlobals::nblk_CWF1 * (i / CGlobals::nblk_CWF1)
                    + i % CGlobals::nblk_CWF1
                    + (CGlobals::np_rows_CWF1 + CGlobals::my_prow_CWF1) % CGlobals::np_rows_CWF1
                        * CGlobals::nblk_CWF1;
                if ig < TNum_CWFs {
                    'port_c_scope_16615: {
                        'port_c_scope_16616: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols_CWF1 {
                                'port_c_scope_16620: {
                                    jg = CGlobals::np_cols_CWF1
                                        * CGlobals::nblk_CWF1
                                        * (j / CGlobals::nblk_CWF1)
                                        + j % CGlobals::nblk_CWF1
                                        + (CGlobals::np_cols_CWF1 + CGlobals::my_pcol_CWF1)
                                            % CGlobals::np_cols_CWF1
                                            * CGlobals::nblk_CWF1;
                                    if jg < TNum_CWFs {
                                        'port_c_scope_16624: {
                                            *Hop.offset((jg * TNum_CWFs + ig) as isize) =
                                                Port_rcadd(
                                                    (*Ws.offset(
                                                        (j * CGlobals::na_rows_CWF1 + i) as isize,
                                                    ))
                                                    .r,
                                                    Port_crmul(
                                                        Port_c(0.0f64, 1.0f64),
                                                        (*Ws.offset(
                                                            (j * CGlobals::na_rows_CWF1 + i)
                                                                as isize,
                                                        ))
                                                        .i,
                                                    ),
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
    pzgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n2,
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
        WFs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::desc_CWF2 as *mut ::core::ffi::c_int,
    );
    if CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16016: {
            'port_c_scope_16017: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::CWF_fileout_Num {
                    'port_c_scope_16164: {
                        if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                            || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_16432: {
                                Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                pnum = 2 as ::core::ffi::c_int
                                    * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                idx = Gc_AN;
                            }
                        } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                            'port_c_scope_16435: {
                                gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                idx = gidx;
                            }
                        }
                        'port_c_scope_16166: {
                            p = 0 as ::core::ffi::c_int;
                            while p < pnum {
                                'port_c_scope_16170: {
                                    q = *MP2.offset(idx as isize) + p;
                                    'port_c_scope_16172: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < n2 {
                                            *(*(*(*(*(*CGlobals::CWF_Coef_NC
                                                .offset(k as isize))
                                            .offset(p as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize) = Port_rcadd(
                                                0.0f64,
                                                Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                            );
                                            i += 1;
                                        }
                                    }
                                    'port_c_scope_16173: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::na_cols_CWF2 {
                                            'port_c_scope_16177: {
                                                jg = CGlobals::np_cols_CWF2
                                                    * CGlobals::nblk_CWF2
                                                    * (j / CGlobals::nblk_CWF2)
                                                    + j % CGlobals::nblk_CWF2
                                                    + (CGlobals::np_cols_CWF2
                                                        + CGlobals::my_pcol_CWF2)
                                                        % CGlobals::np_cols_CWF2
                                                        * CGlobals::nblk_CWF2;
                                                if q == jg {
                                                    'port_c_scope_16181: {
                                                        'port_c_scope_16182: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < CGlobals::na_rows_CWF2 {
                                                                'port_c_scope_16186: {
                                                                    ig = CGlobals::np_rows_CWF2
                                                                        * CGlobals::nblk_CWF2
                                                                        * (i / CGlobals::nblk_CWF2)
                                                                        + i % CGlobals::nblk_CWF2
                                                                        + (CGlobals::np_rows_CWF2
                                                                            + CGlobals::my_prow_CWF2)
                                                                            % CGlobals::np_rows_CWF2
                                                                            * CGlobals::nblk_CWF2;
                                                                    *(*(*(*(*(*CGlobals::CWF_Coef_NC.offset(k as isize))
                                                                        .offset(p as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(ig as isize) = Port_rcadd(
                                                                        (*WFs.offset((j * CGlobals::na_rows_CWF2 + i) as isize)).r,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            (*WFs.offset((j * CGlobals::na_rows_CWF2 + i) as isize)).i,
                                                                        ),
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
                                p += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_16018: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::CWF_fileout_Num {
                    'port_c_scope_16022: {
                        if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                            || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_16091: {
                                Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                pnum = 2 as ::core::ffi::c_int
                                    * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                            }
                        } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                            'port_c_scope_16094: {
                                gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                            }
                        }
                        'port_c_scope_16024: {
                            p = 0 as ::core::ffi::c_int;
                            while p < pnum {
                                'port_c_scope_16028: {
                                    MPI_Allreduce(
                                        MPI_IN_PLACE,
                                        (*(*(*(*(*CGlobals::CWF_Coef_NC.offset(k as isize))
                                            .offset(p as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut dcomplex
                                            as *mut ::core::ffi::c_void,
                                        n2,
                                        &raw mut CGlobals::ompi_mpi_c_double_complex
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        &raw mut CGlobals::ompi_mpi_op_sum
                                            as *mut ::core::ffi::c_void
                                            as MPI_Op,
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
    'port_c_scope_11729: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows_CWF3 {
            'port_c_scope_15764: {
                ig = CGlobals::np_rows_CWF3 * CGlobals::nblk_CWF3 * (i / CGlobals::nblk_CWF3)
                    + i % CGlobals::nblk_CWF3
                    + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3) % CGlobals::np_rows_CWF3
                        * CGlobals::nblk_CWF3
                    + 1 as ::core::ffi::c_int;
                'port_c_scope_15766: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::na_cols_CWF3 {
                        'port_c_scope_15770: {
                            jg = CGlobals::np_cols_CWF3
                                * CGlobals::nblk_CWF3
                                * (j / CGlobals::nblk_CWF3)
                                + j % CGlobals::nblk_CWF3
                                + (CGlobals::np_cols_CWF3 + CGlobals::my_pcol_CWF3)
                                    % CGlobals::np_cols_CWF3
                                    * CGlobals::nblk_CWF3;
                            x = (*ko.offset(ig as isize) - CGlobals::ChemP) * CGlobals::Beta;
                            if x <= -max_x {
                                x = -max_x;
                            }
                            if max_x <= x {
                                x = max_x;
                            }
                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                            tmp = FermiF
                                * ((*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r
                                    * (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r
                                    + (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).i
                                        * (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize))
                                            .i);
                            *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                                .offset(jg as isize) += tmp;
                            *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                                .offset(jg as isize) += tmp * *ko.offset(ig as isize);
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
        (*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        TNum_CWFs,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        MPI_IN_PLACE,
        (*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        TNum_CWFs,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    Sum_Charges = 0.0f64;
    Sum_Energies = 0.0f64;
    'port_c_scope_11735: {
        i = 0 as ::core::ffi::c_int;
        while i < TNum_CWFs {
            'port_c_scope_15652: {
                Sum_Charges += *(*CGlobals::CWF_Charge.offset(0 as ::core::ffi::c_int as isize))
                    .offset(i as isize);
                Sum_Energies += *(*CGlobals::CWF_Energy.offset(0 as ::core::ffi::c_int as isize))
                    .offset(i as isize);
            }
            i += 1;
        }
    }
    if myid == 0 as ::core::ffi::c_int {
        printf(
            b"DM_func=%15.12f  %15.12f per CWF\n\0" as *const u8 as *const ::core::ffi::c_char,
            CGlobals::DM_func,
            CGlobals::DM_func / TNum_CWFs as ::core::ffi::c_double,
        );
    }
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_14813: {
            if myid == Host_ID {
                'port_c_scope_15227: {
                    let mut i0: ::core::ffi::c_int = 0;
                    let mut file_CWF_Charge: [::core::ffi::c_char; 500] = [0; 500];
                    let mut fp_CWF_Charge: *mut FILE = ::core::ptr::null_mut::<FILE>();
                    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
                    let mut sumP: ::core::ffi::c_double = 0.;
                    let mut sumE: ::core::ffi::c_double = 0.;
                    let mut TZ: ::core::ffi::c_double = 0.;
                    TZ = 0.0f64;
                    'port_c_scope_15234: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_15589: {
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
                        'port_c_scope_15238: {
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
                                CGlobals::DM_func / TNum_CWFs as ::core::ffi::c_double,
                            );
                            'port_c_scope_15254: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_15407: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(Gc_AN as isize);
                                        sumP = 0.0f64;
                                        'port_c_scope_15411: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 2 as ::core::ffi::c_int
                                                * *CGlobals::CWF_Num_predefined
                                                    .offset(wan1 as isize)
                                            {
                                                'port_c_scope_15434: {
                                                    sumP += *(*CGlobals::CWF_Charge
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((i0 + i) as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"   %4d %4s     %12.9f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            sumP,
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
                                b"    total=       %12.9f    ideal(neutral)=%12.9f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges,
                                TZ,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\n  Orbitally decomposed populations evaluated by CWF\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_15258: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_15269: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(Gc_AN as isize);
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"\n %4d %4s\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                        );
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"  orbital index\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumP = 0.0f64;
                                        'port_c_scope_15276: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 2 as ::core::ffi::c_int
                                                * *CGlobals::CWF_Num_predefined
                                                    .offset(wan1 as isize)
                                            {
                                                'port_c_scope_15280: {
                                                    fprintf(
                                                        fp_CWF_Charge,
                                                        b"      %2d         %12.9f\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        i,
                                                        *(*CGlobals::CWF_Charge.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((i0 + i) as isize),
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            fclose(fp_CWF_Charge);
                        }
                    } else {
                        'port_c_scope_15239: {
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
        'port_c_scope_14816: {
            if myid == Host_ID {
                'port_c_scope_14819: {
                    let mut i0: ::core::ffi::c_int = 0;
                    let mut file_CWF_Charge: [::core::ffi::c_char; 500] = [0; 500];
                    let mut fp_CWF_Charge: *mut FILE = ::core::ptr::null_mut::<FILE>();
                    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
                    let mut sumP: ::core::ffi::c_double = 0.;
                    let mut sumE: ::core::ffi::c_double = 0.;
                    let mut TZ: ::core::ffi::c_double = 0.;
                    TZ = 0.0f64;
                    'port_c_scope_14826: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_15188: {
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
                        'port_c_scope_14830: {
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
                                CGlobals::DM_func / TNum_CWFs as ::core::ffi::c_double,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"   Group\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_14848: {
                                gidx = 0 as ::core::ffi::c_int;
                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_15003: {
                                        i0 = *MP2.offset(gidx as isize);
                                        sumP = 0.0f64;
                                        'port_c_scope_15006: {
                                            Lidx = 0 as ::core::ffi::c_int;
                                            while Lidx
                                                < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize)
                                            {
                                                'port_c_scope_15025: {
                                                    sumP += *(*CGlobals::CWF_Charge
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((i0 + Lidx) as isize);
                                                }
                                                Lidx += 1;
                                            }
                                        }
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"   %4d          %12.9f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            gidx + 1 as ::core::ffi::c_int,
                                            sumP,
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
                                b"    total=       %12.9f    ideal(neutral)=%12.9f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Sum_Charges,
                                TZ,
                            );
                            fprintf(
                                fp_CWF_Charge,
                                b"\n\n  Decomposed populations evaluated by CWF\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_14852: {
                                gidx = 0 as ::core::ffi::c_int;
                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_14863: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(gidx as isize);
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"\n  Group %4d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            gidx + 1 as ::core::ffi::c_int,
                                        );
                                        fprintf(
                                            fp_CWF_Charge,
                                            b"  orbital index\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        sumP = 0.0f64;
                                        'port_c_scope_14870: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < *CGlobals::Num_CWF_MOs_Group
                                                .offset(gidx as isize)
                                            {
                                                'port_c_scope_14874: {
                                                    fprintf(
                                                        fp_CWF_Charge,
                                                        b"      %2d         %12.9f\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        i + 1 as ::core::ffi::c_int,
                                                        *(*CGlobals::CWF_Charge.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((i0 + i) as isize),
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    gidx += 1;
                                }
                            }
                            fclose(fp_CWF_Charge);
                        }
                    } else {
                        'port_c_scope_14831: {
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
    MPI_Allreduce(
        MPI_IN_PLACE,
        Hop.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex as *mut ::core::ffi::c_void,
        TNum_CWFs * TNum_CWFs,
        &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    if myid == Host_ID {
        'port_c_scope_14346: {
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
                'port_c_scope_14692: {
                    *int_data.offset(0 as ::core::ffi::c_int as isize) = CGlobals::atomnum;
                }
            } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                'port_c_scope_14695: {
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
                'port_c_scope_14576: {
                    'port_c_scope_14611: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_14615: {
                                wan1 = *CGlobals::WhatSpecies.offset(i as isize);
                                *int_data.offset((5 as ::core::ffi::c_int + i) as isize) = 2
                                    as ::core::ffi::c_int
                                    * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                            }
                            i += 1;
                        }
                    }
                }
            } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                'port_c_scope_14579: {
                    'port_c_scope_14580: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Num_CWF_Grouped_Atoms {
                            'port_c_scope_14584: {
                                *int_data.offset((6 as ::core::ffi::c_int + i) as isize) =
                                    *CGlobals::Num_CWF_MOs_Group.offset(i as isize);
                            }
                            i += 1;
                        }
                    }
                }
            }
            if fp_Hop_ok == 1 as ::core::ffi::c_int {
                'port_c_scope_14408: {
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
            if fp_Hop_ok == 1 as ::core::ffi::c_int {
                'port_c_scope_14382: {
                    fwrite(
                        Hop.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<dcomplex>() as size_t,
                        (TNum_CWFs * TNum_CWFs) as size_t,
                        fp_Hop,
                    );
                }
            }
            free(int_data as *mut ::core::ffi::c_void);
            if fp_Hop_ok == 1 as ::core::ffi::c_int {
                fclose(fp_Hop);
            }
        }
    }
    if myid == 0 as ::core::ffi::c_int && CGlobals::CWF_Dis_vs_H == 1 as ::core::ffi::c_int {
        'port_c_scope_13481: {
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
            let mut re: ::core::ffi::c_double = 0.;
            let mut im: ::core::ffi::c_double = 0.;
            let mut t: ::core::ffi::c_double = 0.;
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
                'port_c_scope_13489: {
                    fprintf(
                        fp_Dis_vs_H,
                        b"#\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_Dis_vs_H,
                        b"# GA, GB, i, j, distance (Ang.), Hopping integral (eV)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_Dis_vs_H,
                        b"#\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_13513: {
                            p1 = 0 as ::core::ffi::c_int;
                            'port_c_scope_13991: {
                                GA = 1 as ::core::ffi::c_int;
                                while GA <= CGlobals::atomnum {
                                    'port_c_scope_13995: {
                                        wanA = *CGlobals::WhatSpecies.offset(GA as isize);
                                        p2 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_13998: {
                                            GB = 1 as ::core::ffi::c_int;
                                            while GB <= CGlobals::atomnum {
                                                'port_c_scope_14012: {
                                                    wanB =
                                                        *CGlobals::WhatSpecies.offset(GB as isize);
                                                    dx = *(*CGlobals::Gxyz.offset(GB as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::Gxyz.offset(GA as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                    dy = *(*CGlobals::Gxyz.offset(GB as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::Gxyz.offset(GA as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                    dz = *(*CGlobals::Gxyz.offset(GB as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                        - *(*CGlobals::Gxyz.offset(GA as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                    dis = sqrt(dx * dx + dy * dy + dz * dz);
                                                    'port_c_scope_14018: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::CWF_Num_predefined
                                                            .offset(wanA as isize)
                                                        {
                                                            'port_c_scope_14032: {
                                                                'port_c_scope_14033: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < *CGlobals::CWF_Num_predefined
                                                                        .offset(wanB as isize)
                                                                    {
                                                                        'port_c_scope_14037: {
                                                                            re = (*Hop.offset(
                                                                                ((p2 + j)
                                                                                    * TNum_CWFs
                                                                                    + (p1 + i))
                                                                                    as isize,
                                                                            ))
                                                                            .r;
                                                                            im = (*Hop.offset(
                                                                                ((p2 + j)
                                                                                    * TNum_CWFs
                                                                                    + (p1 + i))
                                                                                    as isize,
                                                                            ))
                                                                            .i;
                                                                            t = sqrt(
                                                                                re * re + im * im,
                                                                            ) * eV2Hartree;
                                                                            fprintf(
                                                                                fp_Dis_vs_H,
                                                                                b"%2d %2d %2d %2d  %18.15f %18.15f\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                GA,
                                                                                GB,
                                                                                i,
                                                                                j,
                                                                                dis * BohrR,
                                                                                t,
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
                                        p1 += *CGlobals::CWF_Num_predefined.offset(wanA as isize);
                                    }
                                    GA += 1;
                                }
                            }
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                        'port_c_scope_13516: {
                            p1 = 0 as ::core::ffi::c_int;
                            'port_c_scope_13518: {
                                gidx1 = 0 as ::core::ffi::c_int;
                                while gidx1 < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_13522: {
                                        xA = 0.0f64;
                                        yA = 0.0f64;
                                        zA = 0.0f64;
                                        'port_c_scope_13526: {
                                            Lidx1 = 0 as ::core::ffi::c_int;
                                            while Lidx1
                                                < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                    .offset(gidx1 as isize)
                                            {
                                                'port_c_scope_13903: {
                                                    GA = *(*CGlobals::CWF_Grouped_Atoms
                                                        .offset(gidx1 as isize))
                                                    .offset(Lidx1 as isize);
                                                    xA += *(*CGlobals::Gxyz.offset(GA as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    yA += *(*CGlobals::Gxyz.offset(GA as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    zA += *(*CGlobals::Gxyz.offset(GA as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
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
                                        'port_c_scope_13531: {
                                            gidx2 = 0 as ::core::ffi::c_int;
                                            while gidx2 < CGlobals::Num_CWF_Grouped_Atoms {
                                                'port_c_scope_13546: {
                                                    xB = 0.0f64;
                                                    yB = 0.0f64;
                                                    zB = 0.0f64;
                                                    'port_c_scope_13550: {
                                                        Lidx2 = 0 as ::core::ffi::c_int;
                                                        while Lidx2
                                                            < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                .offset(gidx2 as isize)
                                                        {
                                                            'port_c_scope_13789: {
                                                                GB =
                                                                    *(*CGlobals::CWF_Grouped_Atoms
                                                                        .offset(gidx2 as isize))
                                                                    .offset(Lidx2 as isize);
                                                                xB += *(*CGlobals::Gxyz
                                                                    .offset(GB as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                yB += *(*CGlobals::Gxyz
                                                                    .offset(GB as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                zB += *(*CGlobals::Gxyz
                                                                    .offset(GB as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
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
                                                    dis = sqrt(dx * dx + dy * dy + dz * dz);
                                                    'port_c_scope_13558: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Num_CWF_MOs_Group
                                                            .offset(gidx1 as isize)
                                                        {
                                                            'port_c_scope_13573: {
                                                                'port_c_scope_13574: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < *CGlobals::Num_CWF_MOs_Group
                                                                        .offset(gidx2 as isize)
                                                                    {
                                                                        'port_c_scope_13578: {
                                                                            re = (*Hop.offset(
                                                                                ((p2 + j)
                                                                                    * TNum_CWFs
                                                                                    + (p1 + i))
                                                                                    as isize,
                                                                            ))
                                                                            .r;
                                                                            im = (*Hop.offset(
                                                                                ((p2 + j)
                                                                                    * TNum_CWFs
                                                                                    + (p1 + i))
                                                                                    as isize,
                                                                            ))
                                                                            .i;
                                                                            t = sqrt(
                                                                                re * re + im * im,
                                                                            ) * eV2Hartree;
                                                                            fprintf(
                                                                                fp_Dis_vs_H,
                                                                                b"%2d %2d %2d %2d  %18.15f %18.15f\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                gidx1 + 1 as ::core::ffi::c_int,
                                                                                gidx2 + 1 as ::core::ffi::c_int,
                                                                                i,
                                                                                j,
                                                                                dis * BohrR,
                                                                                t,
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
                                        p1 += *CGlobals::Num_CWF_MOs_Group.offset(gidx1 as isize);
                                    }
                                    gidx1 += 1;
                                }
                            }
                        }
                    }
                    fclose(fp_Dis_vs_H);
                }
            } else {
                'port_c_scope_13490: {
                    printf(
                        b"Could not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fDis_vs_H as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    free(Hop as *mut ::core::ffi::c_void);
    free(TmpEVec1 as *mut ::core::ffi::c_void);
    free(MP2 as *mut ::core::ffi::c_void);
    free(InProd as *mut ::core::ffi::c_void);
    free(InProd_BasisFunc as *mut ::core::ffi::c_void);
    free(C2 as *mut ::core::ffi::c_void);
    'port_c_scope_11747: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_13414: {
                free(*S1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S1 as *mut ::core::ffi::c_void);
    free(sv as *mut ::core::ffi::c_void);
    free(rwork as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
    Allocate_Free_Cluster_NonCol_CWF(
        2 as ::core::ffi::c_int,
        n2,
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
unsafe extern "C" fn Allocate_Free_Cluster_NonCol_CWF(
    mut todo_flag: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut TNum_CWFs: ::core::ffi::c_int,
    mut Cs: *mut *mut dcomplex,
    mut Hs: *mut *mut dcomplex,
    mut Vs: *mut *mut dcomplex,
    mut Ws: *mut *mut dcomplex,
    mut EVs_PAO: *mut *mut dcomplex,
    mut WFs: *mut *mut dcomplex,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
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
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_11942: {
            CGlobals::np_cols_CWF1 = sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs % CGlobals::np_cols_CWF1 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF1 -= 1;
                if !(CGlobals::np_cols_CWF1 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF1 = numprocs / CGlobals::np_cols_CWF1;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF1 > MaxN
                || nblk_m * CGlobals::np_cols_CWF1 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_13282: {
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
            CGlobals::my_prow_CWF1 = myid / CGlobals::np_cols_CWF1;
            CGlobals::my_pcol_CWF1 = myid % CGlobals::np_cols_CWF1;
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
            CGlobals::bhandle1_CWF1 = Csys2blacs_handle(CGlobals::mpi_comm_level1);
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
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF1 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF1 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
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
            CGlobals::np_cols_CWF2 = sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs % CGlobals::np_cols_CWF2 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF2 -= 1;
                if !(CGlobals::np_cols_CWF2 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF2 = numprocs / CGlobals::np_cols_CWF2;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF2 > n2
                || nblk_m * CGlobals::np_cols_CWF2 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_13026: {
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
            CGlobals::my_prow_CWF2 = myid / CGlobals::np_cols_CWF2;
            CGlobals::my_pcol_CWF2 = myid % CGlobals::np_cols_CWF2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_CWF2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows_CWF2,
                CGlobals::np_cols_CWF2,
            );
            CGlobals::na_rows_CWF2 = numroc_(
                &raw mut n2,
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
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            descinit_(
                &raw mut CGlobals::desc_CWF2 as *mut ::core::ffi::c_int,
                &raw mut n2,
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
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF2 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF2 as size_t),
            ) as *mut dcomplex;
            CGlobals::np_cols_CWF3 = sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs % CGlobals::np_cols_CWF3 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF3 -= 1;
                if !(CGlobals::np_cols_CWF3 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF3 = numprocs / CGlobals::np_cols_CWF3;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF3 > MaxN
                || nblk_m * CGlobals::np_cols_CWF3 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_12752: {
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
            CGlobals::my_prow_CWF3 = myid / CGlobals::np_cols_CWF3;
            CGlobals::my_pcol_CWF3 = myid % CGlobals::np_cols_CWF3;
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
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF3 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF3 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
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
            CGlobals::np_cols_CWF4 = sqrt(numprocs as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs % CGlobals::np_cols_CWF4 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF4 -= 1;
                if !(CGlobals::np_cols_CWF4 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF4 = numprocs / CGlobals::np_cols_CWF4;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF4 > n2 || nblk_m * CGlobals::np_cols_CWF4 > MaxN)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_12492: {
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
            CGlobals::my_prow_CWF4 = myid / CGlobals::np_cols_CWF4;
            CGlobals::my_pcol_CWF4 = myid % CGlobals::np_cols_CWF4;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_CWF4,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows_CWF4,
                CGlobals::np_cols_CWF4,
            );
            CGlobals::na_rows_CWF4 = numroc_(
                &raw mut n2,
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
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF4 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF4 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            descinit_(
                &raw mut CGlobals::desc_CWF4 as *mut ::core::ffi::c_int,
                &raw mut n2,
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
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut dcomplex;
            *Hs = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut dcomplex;
            *Vs = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut dcomplex;
            *Ws = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut dcomplex;
            *EVs_PAO = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max_CWF4 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max_CWF4 as size_t),
            ) as *mut dcomplex;
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_12025: {
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Cs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Hs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Vs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: Ws  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF3 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF3 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: WFs \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF2 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_CWF: EVs_PAO\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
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
        'port_c_scope_11822: {
            free(*Cs as *mut ::core::ffi::c_void);
            free(*Hs as *mut ::core::ffi::c_void);
            free(*Vs as *mut ::core::ffi::c_void);
            free(*Ws as *mut ::core::ffi::c_void);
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
pub unsafe extern "C" fn Calc_Hybrid_AO_NonCol(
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
    let mut mul: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut DMS: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EVal: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut carray: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut F: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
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
    carray = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(8 as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    DMS = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(4 as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    EVal = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_29864: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_30109: {
                'port_c_scope_30110: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 4 as ::core::ffi::c_int
                        * CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                        * CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                    {
                        *DMS.offset(i as isize) = Complex(0.0f64, 0.0f64);
                        i += 1;
                    }
                }
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                NumLNOs = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int {
                    'port_c_scope_30117: {
                        let mut mul: ::core::ffi::c_int = 0;
                        let mut m: ::core::ffi::c_int = 0;
                        let mut l2: ::core::ffi::c_int = 0;
                        let mut mul2: ::core::ffi::c_int = 0;
                        let mut m2: ::core::ffi::c_int = 0;
                        i = 0 as ::core::ffi::c_int;
                        'port_c_scope_30269: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                'port_c_scope_30348: {
                                    'port_c_scope_30349: {
                                        mul = 0 as ::core::ffi::c_int;
                                        while mul
                                            < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                .offset(l as isize)
                                        {
                                            'port_c_scope_30353: {
                                                'port_c_scope_30354: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < 2 as ::core::ffi::c_int * l
                                                        + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_30358: {
                                                            if *(*(*CGlobals::CWF_Guiding_AO
                                                                .offset(wan1 as isize))
                                                            .offset(l as isize))
                                                            .offset(mul as isize)
                                                                == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_30364: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    'port_c_scope_30366: {
                                                                        l2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while l2
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    wan1 as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_30370: {
                                                                                'port_c_scope_30371: {
                                                                                    mul2 = 0 as ::core::ffi::c_int;
                                                                                    while mul2
                                                                                        < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                            .offset(l2 as isize)
                                                                                    {
                                                                                        'port_c_scope_30375: {
                                                                                            'port_c_scope_30376: {
                                                                                                m2 = 0 as ::core::ffi::c_int;
                                                                                                while m2
                                                                                                    < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                                {
                                                                                                    'port_c_scope_30380: {
                                                                                                        if *(*(*CGlobals::CWF_Guiding_AO.offset(wan1 as isize))
                                                                                                            .offset(l2 as isize))
                                                                                                            .offset(mul2 as isize) == 1 as ::core::ffi::c_int
                                                                                                        {
                                                                                                            'port_c_scope_30386: {
                                                                                                                (*DMS
                                                                                                                    .offset((2 as ::core::ffi::c_int * tno1 * j + i) as isize))
                                                                                                                    .r = -*(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize);
                                                                                                                (*DMS
                                                                                                                    .offset(
                                                                                                                        (2 as ::core::ffi::c_int * tno1 * (j + tno1) + i + tno1)
                                                                                                                            as isize,
                                                                                                                    ))
                                                                                                                    .r = -*(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize);
                                                                                                                (*DMS
                                                                                                                    .offset(
                                                                                                                        (2 as ::core::ffi::c_int * tno1 * (j + tno1) + i) as isize,
                                                                                                                    ))
                                                                                                                    .r = -*(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize);
                                                                                                                (*DMS
                                                                                                                    .offset(
                                                                                                                        (2 as ::core::ffi::c_int * tno1 * i + j + tno1) as isize,
                                                                                                                    ))
                                                                                                                    .r = -*(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(i as isize);
                                                                                                                (*DMS
                                                                                                                    .offset(
                                                                                                                        (2 as ::core::ffi::c_int * tno1 * (j + tno1) + i) as isize,
                                                                                                                    ))
                                                                                                                    .i = -*(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize);
                                                                                                                (*DMS
                                                                                                                    .offset(
                                                                                                                        (2 as ::core::ffi::c_int * tno1 * i + j + tno1) as isize,
                                                                                                                    ))
                                                                                                                    .i = *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(i as isize);
                                                                                                                (*DMS
                                                                                                                    .offset((2 as ::core::ffi::c_int * tno1 * j + i) as isize))
                                                                                                                    .i = -*(*(*(*(*(*CGlobals::iDM
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize);
                                                                                                                (*DMS
                                                                                                                    .offset(
                                                                                                                        (2 as ::core::ffi::c_int * tno1 * (j + tno1) + i + tno1)
                                                                                                                            as isize,
                                                                                                                    ))
                                                                                                                    .i = -*(*(*(*(*(*CGlobals::iDM
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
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
                        lapack_zheev(2 as ::core::ffi::c_int * tno1, DMS, EVal);
                        'port_c_scope_30271: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 2 as ::core::ffi::c_int * NumLNOs {
                                'port_c_scope_30275: {
                                    'port_c_scope_30276: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 2 as ::core::ffi::c_int * tno1 {
                                            'port_c_scope_30280: {
                                                *(*CGlobals::QAO2_coes.offset(Gc_AN as isize))
                                                    .offset(
                                                        (2 as ::core::ffi::c_int * tno1 * j + i)
                                                            as isize,
                                                    ) = *DMS.offset(
                                                    (2 as ::core::ffi::c_int * tno1 * j + i)
                                                        as isize,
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
                    'port_c_scope_30120: {
                        let mut mul: ::core::ffi::c_int = 0;
                        let mut n0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        let mut n1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                        'port_c_scope_30122: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                'port_c_scope_30126: {
                                    'port_c_scope_30127: {
                                        mul = 0 as ::core::ffi::c_int;
                                        while mul
                                            < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                .offset(l as isize)
                                        {
                                            'port_c_scope_30131: {
                                                'port_c_scope_30132: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < 2 as ::core::ffi::c_int * l
                                                        + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_30136: {
                                                            if *(*(*CGlobals::CWF_Guiding_AO
                                                                .offset(wan1 as isize))
                                                            .offset(l as isize))
                                                            .offset(mul as isize)
                                                                == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_30144: {
                                                                    *(*CGlobals::QAO2_coes
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(
                                                                        (2 as ::core::ffi::c_int
                                                                            * tno1
                                                                            * n1
                                                                            + n0)
                                                                            as isize,
                                                                    ) = Complex(1.0f64, 0.0f64);
                                                                    *(*CGlobals::QAO2_coes
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(
                                                                        (2 as ::core::ffi::c_int
                                                                            * tno1
                                                                            * (NumLNOs + n1)
                                                                            + tno1
                                                                            + n0)
                                                                            as isize,
                                                                    ) = Complex(1.0f64, 0.0f64);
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
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_29865: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_29908: {
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                NumLNOs = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                'port_c_scope_29912: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 4 as ::core::ffi::c_int * tno1 * NumLNOs {
                        'port_c_scope_30017: {
                            *carray.offset((2 as ::core::ffi::c_int * i) as isize) =
                                (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize)).offset(i as isize))
                                    .r;
                            *carray.offset(
                                (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize,
                            ) = (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize)).offset(i as isize))
                                .i;
                        }
                        i += 1;
                    }
                }
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    carray.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    8 as ::core::ffi::c_int * tno1 * NumLNOs,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                'port_c_scope_29914: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 4 as ::core::ffi::c_int * tno1 * NumLNOs {
                        'port_c_scope_29918: {
                            (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize)).offset(i as isize)).r =
                                *carray.offset((2 as ::core::ffi::c_int * i) as isize);
                            (*(*CGlobals::QAO2_coes.offset(Gc_AN as isize)).offset(i as isize)).i =
                                *carray.offset(
                                    (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                        as isize,
                                );
                        }
                        i += 1;
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    free(carray as *mut ::core::ffi::c_void);
    free(DMS as *mut ::core::ffi::c_void);
    free(EVal as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn Calc_MO_in_Bulk_NonCol(
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut iCDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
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
    let mut dim2: ::core::ffi::c_int = 0;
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
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut csum0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Smo: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut DMmo: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Hmo: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Smo2: *mut *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut *mut dcomplex>();
    let mut DMmo2: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
    let mut Hmo2: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
    let mut DMS: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut DMS2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut OLPgidx: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Hgidx: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut EVec: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WI: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut EVal: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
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
        'port_c_scope_29745: {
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
    CGlobals::CWF_Guiding_MOs_NC = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Num_CWF_Grouped_Atoms as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_23777: {
        gidx = 0 as ::core::ffi::c_int;
        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
            'port_c_scope_23929: {
                MP3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_23932: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_29649: {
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
                dim2 = 2 as ::core::ffi::c_int * k;
                tnum = 0 as ::core::ffi::c_int;
                'port_c_scope_23936: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_29533: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_29537: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_29541: {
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
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(dim2 as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_23938: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 * dim2 {
                        *DMS.offset(i as isize) = Complex(0.0f64, 0.0f64);
                        i += 1;
                    }
                }
                DMS2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(dim2 as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_23940: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 * dim2 {
                        *DMS2.offset(i as isize) = Complex(0.0f64, 0.0f64);
                        i += 1;
                    }
                }
                EVal = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut ::core::ffi::c_double;
                EVec = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(dim2 as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut dcomplex;
                WI = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut ::core::ffi::c_double;
                IWORK = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut ::core::ffi::c_int;
                OLPgidx = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_23946: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 {
                        'port_c_scope_29328: {
                            let fresh1 = &raw mut *OLPgidx.offset(i as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(dim2 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_29330: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim2 {
                                    *(*OLPgidx.offset(i as isize)).offset(j as isize) = Port_rcadd(
                                        0.0f64,
                                        Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                    );
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Hgidx = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(dim2 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_23948: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 {
                        'port_c_scope_29253: {
                            let fresh2 = &raw mut *Hgidx.offset(i as isize);
                            *fresh2 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(dim2 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_29255: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim2 {
                                    *(*Hgidx.offset(i as isize)).offset(j as isize) = Port_rcadd(
                                        0.0f64,
                                        Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                    );
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Smo = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(tnum as size_t),
                ) as *mut dcomplex;
                'port_c_scope_23950: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnum {
                        *Smo.offset(i as isize) =
                            Port_rcadd(0.0f64, Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)));
                        i += 1;
                    }
                }
                DMmo = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_23952: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_29138: {
                            let fresh3 = &raw mut *DMmo.offset(k as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(tnum as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_29140: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnum {
                                    *(*DMmo.offset(k as isize)).offset(i as isize) = Port_rcadd(
                                        0.0f64,
                                        Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                    );
                                    i += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                Hmo = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_23954: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_29065: {
                            let fresh4 = &raw mut *Hmo.offset(k as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(tnum as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_29067: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnum {
                                    *(*Hmo.offset(k as isize)).offset(i as isize) = Port_rcadd(
                                        0.0f64,
                                        Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                    );
                                    i += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                Smo2 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t,
                    ),
                ) as *mut *mut *mut *mut dcomplex;
                'port_c_scope_23956: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_28831: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            let fresh5 = &raw mut *Smo2.offset(Lidx as isize);
                            *fresh5 = malloc(
                                (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(GA_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut *mut *mut dcomplex;
                            'port_c_scope_28836: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_28840: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        let fresh6 = &raw mut *(*Smo2.offset(Lidx as isize))
                                            .offset(h_AN as isize);
                                        *fresh6 = malloc(
                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut *mut dcomplex;
                                        'port_c_scope_28845: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_28849: {
                                                    let fresh7 = &raw mut *(*(*Smo2
                                                        .offset(Lidx as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh7 = malloc(
                                                        (::core::mem::size_of::<dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(tno2 as size_t),
                                                    )
                                                        as *mut dcomplex;
                                                    'port_c_scope_28851: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            *(*(*(*Smo2.offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = Port_rcadd(
                                                                0.0f64,
                                                                Port_rcmul(
                                                                    0.0f64,
                                                                    Port_c(0.0f64, 1.0f64),
                                                                ),
                                                            );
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
                    (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut *mut *mut *mut dcomplex;
                'port_c_scope_23958: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_28554: {
                            let fresh8 = &raw mut *DMmo2.offset(k as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(
                                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                            as size_t,
                                    ),
                            ) as *mut *mut *mut *mut dcomplex;
                            'port_c_scope_28556: {
                                Lidx = 0 as ::core::ffi::c_int;
                                while Lidx
                                    < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                {
                                    'port_c_scope_28560: {
                                        GA_AN = *(*CGlobals::CWF_Grouped_Atoms
                                            .offset(gidx as isize))
                                        .offset(Lidx as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                        let fresh9 = &raw mut *(*DMmo2.offset(k as isize))
                                            .offset(Lidx as isize);
                                        *fresh9 = malloc(
                                            (::core::mem::size_of::<*mut *mut dcomplex>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*CGlobals::FNAN.offset(GA_AN as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut *mut dcomplex;
                                        'port_c_scope_28565: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_28569: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(h_AN as isize);
                                                    wan2 = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                        .offset(wan2 as isize);
                                                    let fresh10 = &raw mut *(*(*DMmo2
                                                        .offset(k as isize))
                                                    .offset(Lidx as isize))
                                                    .offset(h_AN as isize);
                                                    *fresh10 = malloc(
                                                        (::core::mem::size_of::<*mut dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(tno1 as size_t),
                                                    )
                                                        as *mut *mut dcomplex;
                                                    'port_c_scope_28574: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno1 {
                                                            'port_c_scope_28578: {
                                                                let fresh11 =
                                                                    &raw mut *(*(*(*DMmo2
                                                                        .offset(k as isize))
                                                                    .offset(Lidx as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize);
                                                                *fresh11 =
                                                                    malloc(
                                                                        (::core::mem::size_of::<
                                                                            dcomplex,
                                                                        >(
                                                                        )
                                                                            as size_t)
                                                                            .wrapping_mul(
                                                                                tno2 as size_t,
                                                                            ),
                                                                    )
                                                                        as *mut dcomplex;
                                                                'port_c_scope_28580: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tno2 {
                                                                        *(*(*(*(*DMmo2
                                                                            .offset(
                                                                                k as isize,
                                                                            ))
                                                                        .offset(Lidx as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) =
                                                                            Port_rcadd(
                                                                                0.0f64,
                                                                                Port_rcmul(
                                                                                    0.0f64,
                                                                                    Port_c(
                                                                                        0.0f64,
                                                                                        1.0f64,
                                                                                    ),
                                                                                ),
                                                                            );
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
                        }
                        k += 1;
                    }
                }
                Hmo2 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut *mut *mut *mut dcomplex;
                'port_c_scope_23960: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_28277: {
                            let fresh12 = &raw mut *Hmo2.offset(k as isize);
                            *fresh12 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(
                                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut dcomplex;
                            'port_c_scope_28279: {
                                Lidx = 0 as ::core::ffi::c_int;
                                while Lidx
                                    < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                {
                                    'port_c_scope_28283: {
                                        GA_AN = *(*CGlobals::CWF_Grouped_Atoms
                                            .offset(gidx as isize))
                                        .offset(Lidx as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                        let fresh13 = &raw mut *(*Hmo2.offset(k as isize))
                                            .offset(Lidx as isize);
                                        *fresh13 = malloc(
                                            (::core::mem::size_of::<*mut *mut dcomplex>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*CGlobals::FNAN.offset(GA_AN as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut *mut dcomplex;
                                        'port_c_scope_28288: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_28292: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(h_AN as isize);
                                                    wan2 = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                        .offset(wan2 as isize);
                                                    let fresh14 = &raw mut *(*(*Hmo2
                                                        .offset(k as isize))
                                                    .offset(Lidx as isize))
                                                    .offset(h_AN as isize);
                                                    *fresh14 = malloc(
                                                        (::core::mem::size_of::<*mut dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(tno1 as size_t),
                                                    )
                                                        as *mut *mut dcomplex;
                                                    'port_c_scope_28297: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno1 {
                                                            'port_c_scope_28301: {
                                                                let fresh15 =
                                                                    &raw mut *(*(*(*Hmo2
                                                                        .offset(k as isize))
                                                                    .offset(Lidx as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize);
                                                                *fresh15 =
                                                                    malloc(
                                                                        (::core::mem::size_of::<
                                                                            dcomplex,
                                                                        >(
                                                                        )
                                                                            as size_t)
                                                                            .wrapping_mul(
                                                                                tno2 as size_t,
                                                                            ),
                                                                    )
                                                                        as *mut dcomplex;
                                                                'port_c_scope_28303: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tno2 {
                                                                        *(*(*(*(*Hmo2.offset(
                                                                            k as isize,
                                                                        ))
                                                                        .offset(Lidx as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) =
                                                                            Port_rcadd(
                                                                                0.0f64,
                                                                                Port_rcmul(
                                                                                    0.0f64,
                                                                                    Port_c(
                                                                                        0.0f64,
                                                                                        1.0f64,
                                                                                    ),
                                                                                ),
                                                                            );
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
                        }
                        k += 1;
                    }
                }
                RMI0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_23962: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_28158: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            let fresh16 = &raw mut *RMI0.offset(Lidx as isize);
                            *fresh16 = malloc(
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
                            'port_c_scope_28161: {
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
                'port_c_scope_23964: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_27588: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_27593: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_27597: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        'port_c_scope_27601: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_27605: {
                                                    'port_c_scope_27606: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_27610: {
                                                                if *CGlobals::G2ID
                                                                    .offset(GA_AN as isize)
                                                                    == myid
                                                                    && (0 as ::core::ffi::c_int)
                                                                        < MA_AN
                                                                {
                                                                    'port_c_scope_27616: {
                                                                        *Smo.offset(tnum as isize) = Port_rcadd(
                                                                            *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize),
                                                                            Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                        );
                                                                        *(*DMmo.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(tnum as isize) = Port_rcadd(
                                                                            *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize),
                                                                            Port_rcmul(
                                                                                *(*(*(*(*iCDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize),
                                                                                Port_c(0.0f64, 1.0f64),
                                                                            ),
                                                                        );
                                                                        *(*DMmo.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(tnum as isize) = Port_rcadd(
                                                                            *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize),
                                                                            Port_rcmul(
                                                                                *(*(*(*(*iCDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize),
                                                                                Port_c(0.0f64, 1.0f64),
                                                                            ),
                                                                        );
                                                                        *(*DMmo.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(tnum as isize) = Port_rcadd(
                                                                            *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize),
                                                                            Port_rcmul(
                                                                                *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize),
                                                                                Port_c(0.0f64, 1.0f64),
                                                                            ),
                                                                        );
                                                                        *(*Hmo.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(tnum as isize) = Port_rcadd(
                                                                            *(*(*(*(*CGlobals::H.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize),
                                                                            Port_rcmul(
                                                                                *(*(*(*(*CGlobals::iHNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize),
                                                                                Port_c(0.0f64, 1.0f64),
                                                                            ),
                                                                        );
                                                                        *(*Hmo.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(tnum as isize) = Port_rcadd(
                                                                            *(*(*(*(*CGlobals::H.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize),
                                                                            Port_rcmul(
                                                                                *(*(*(*(*CGlobals::iHNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize),
                                                                                Port_c(0.0f64, 1.0f64),
                                                                            ),
                                                                        );
                                                                        *(*Hmo.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(tnum as isize) = Port_rcadd(
                                                                            *(*(*(*(*CGlobals::H.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize),
                                                                            Port_rcmul(
                                                                                *(*(*(*(*CGlobals::H.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize),
                                                                                Port_c(0.0f64, 1.0f64),
                                                                            ),
                                                                        );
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
                    Smo.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex
                        as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                        as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*DMmo.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut dcomplex as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                        as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*DMmo.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut dcomplex as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                        as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*DMmo.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut dcomplex as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                        as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Hmo.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut dcomplex as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                        as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Hmo.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut dcomplex as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                        as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Hmo.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut dcomplex as *mut ::core::ffi::c_void,
                    tnum,
                    &raw mut CGlobals::ompi_mpi_c_double_complex as *mut ::core::ffi::c_void
                        as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_23973: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_27013: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_27017: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_27021: {
                                        Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(h_AN as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        'port_c_scope_27025: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_27029: {
                                                    'port_c_scope_27030: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_27034: {
                                                                *(*(*(*Smo2
                                                                    .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *Smo.offset(k as isize);
                                                                *(*(*(*(*DMmo2.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*DMmo
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(k as isize);
                                                                *(*(*(*(*DMmo2.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*DMmo
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(k as isize);
                                                                *(*(*(*(*DMmo2.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*DMmo
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(k as isize);
                                                                *(*(*(*(*Hmo2.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*Hmo
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(k as isize);
                                                                *(*(*(*(*Hmo2.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*Hmo
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(k as isize);
                                                                *(*(*(*(*Hmo2.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Lidx as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*Hmo
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(k as isize);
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
                free(Smo as *mut ::core::ffi::c_void);
                'port_c_scope_23975: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_26984: {
                            free(*DMmo.offset(k as isize) as *mut ::core::ffi::c_void);
                        }
                        k += 1;
                    }
                }
                free(DMmo as *mut ::core::ffi::c_void);
                'port_c_scope_23977: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_26955: {
                            free(*Hmo.offset(k as isize) as *mut ::core::ffi::c_void);
                        }
                        k += 1;
                    }
                }
                free(Hmo as *mut ::core::ffi::c_void);
                'port_c_scope_23979: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_26759: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                            if *CGlobals::G2ID.offset(GA_AN as isize) == myid
                                && (0 as ::core::ffi::c_int) < MA_AN
                            {
                                'port_c_scope_26764: {
                                    'port_c_scope_26825: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_26829: {
                                                'port_c_scope_26830: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_26834: {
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
                                'port_c_scope_26765: {
                                    'port_c_scope_26766: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_26770: {
                                                'port_c_scope_26771: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_26775: {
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
                'port_c_scope_23980: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_26677: {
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
                'port_c_scope_23981: {
                    Lidx1 = 0 as ::core::ffi::c_int;
                    while Lidx1 < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_25891: {
                            i0 = *MP3.offset(Lidx1 as isize);
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx1 as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_25896: {
                                Lidx2 = 0 as ::core::ffi::c_int;
                                while Lidx2
                                    < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                {
                                    'port_c_scope_25900: {
                                        j0 = *MP3.offset(Lidx2 as isize);
                                        GB_AN = *(*CGlobals::CWF_Grouped_Atoms
                                            .offset(gidx as isize))
                                        .offset(Lidx2 as isize);
                                        wan2 = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                        h_AN3 = -(1 as ::core::ffi::c_int);
                                        'port_c_scope_25906: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_26472: {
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
                                                        'port_c_scope_26480: {
                                                            h_AN3 = h_AN;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        if 0 as ::core::ffi::c_int <= h_AN3 {
                                            'port_c_scope_25909: {
                                                'port_c_scope_25910: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_25914: {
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
                                                                'port_c_scope_25921: {
                                                                    'port_c_scope_25922: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_25926: {
                                                                                'port_c_scope_25927: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_25931: {
                                                                                            csum0 = Port_rcadd(
                                                                                                0.0f64,
                                                                                                Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                                            );
                                                                                            csum1 = Port_rcadd(
                                                                                                0.0f64,
                                                                                                Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                                            );
                                                                                            csum2 = Port_rcadd(
                                                                                                0.0f64,
                                                                                                Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                                            );
                                                                                            'port_c_scope_25935: {
                                                                                                k = 0 as ::core::ffi::c_int;
                                                                                                while k < tno3 {
                                                                                                    'port_c_scope_26174: {
                                                                                                        csum0 = Port_cadd(
                                                                                                            csum0,
                                                                                                            Port_cmul(
                                                                                                                *(*(*(*(*DMmo2.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Lidx1 as isize))
                                                                                                                    .offset(h_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(k as isize),
                                                                                                                *(*(*(*Smo2.offset(Lidx2 as isize)).offset(h_AN2 as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(k as isize),
                                                                                                            ),
                                                                                                        );
                                                                                                        csum1 = Port_cadd(
                                                                                                            csum1,
                                                                                                            Port_cmul(
                                                                                                                *(*(*(*(*DMmo2.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Lidx1 as isize))
                                                                                                                    .offset(h_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(k as isize),
                                                                                                                *(*(*(*Smo2.offset(Lidx2 as isize)).offset(h_AN2 as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(k as isize),
                                                                                                            ),
                                                                                                        );
                                                                                                        csum2 = Port_cadd(
                                                                                                            csum2,
                                                                                                            Port_cmul(
                                                                                                                *(*(*(*(*DMmo2.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Lidx1 as isize))
                                                                                                                    .offset(h_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(k as isize),
                                                                                                                *(*(*(*Smo2.offset(Lidx2 as isize)).offset(h_AN2 as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(k as isize),
                                                                                                            ),
                                                                                                        );
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            (*DMS.offset(((j0 + j) * dim2 + (i0 + i)) as isize)).r
                                                                                                += csum0.r;
                                                                                            (*DMS.offset(((j0 + j) * dim2 + (i0 + i)) as isize)).i
                                                                                                += csum0.i;
                                                                                            (*DMS
                                                                                                .offset(((j0 + j + dim) * dim2 + (i0 + i + dim)) as isize))
                                                                                                .r += csum1.r;
                                                                                            (*DMS
                                                                                                .offset(((j0 + j + dim) * dim2 + (i0 + i + dim)) as isize))
                                                                                                .i += csum1.i;
                                                                                            (*DMS.offset(((j0 + j + dim) * dim2 + (i0 + i)) as isize)).r
                                                                                                += csum2.r;
                                                                                            (*DMS.offset(((j0 + j + dim) * dim2 + (i0 + i)) as isize)).i
                                                                                                += csum2.i;
                                                                                            (*DMS.offset(((i0 + i) * dim2 + (j0 + j + dim)) as isize)).r
                                                                                                += csum2.r;
                                                                                            (*DMS.offset(((i0 + i) * dim2 + (j0 + j + dim)) as isize)).i
                                                                                                -= csum2.i;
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
                let mut alpha: dcomplex = dcomplex {
                    r: -1.0f64,
                    i: 0.0f64,
                };
                let mut beta: dcomplex = dcomplex {
                    r: 0.0f64,
                    i: 0.0f64,
                };
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut dim2,
                    &raw mut dim2,
                    &raw mut dim2,
                    &raw mut alpha,
                    DMS,
                    &raw mut dim2,
                    DMS,
                    &raw mut dim2,
                    &raw mut beta,
                    DMS2,
                    &raw mut dim2,
                );
                lapack_zheev(dim2, DMS2, EVal);
                'port_c_scope_23986: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 {
                        *EVal.offset(i as isize) = sqrt(fabs(*EVal.offset(i as isize)));
                        i += 1;
                    }
                }
                'port_c_scope_23987: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 * dim2 {
                        *EVec.offset(i as isize) = Port_rcadd(
                            (*DMS2.offset(i as isize)).r,
                            Port_rcmul((*DMS2.offset(i as isize)).i, Port_c(0.0f64, 1.0f64)),
                        );
                        i += 1;
                    }
                }
                'port_c_scope_23988: {
                    Lidx1 = 0 as ::core::ffi::c_int;
                    while Lidx1 < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_25088: {
                            i0 = *MP3.offset(Lidx1 as isize);
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx1 as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_25093: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_25097: {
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
                                            'port_c_scope_25105: {
                                                'port_c_scope_25106: {
                                                    Lidx2 = 0 as ::core::ffi::c_int;
                                                    while Lidx2
                                                        < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                            .offset(gidx as isize)
                                                    {
                                                        'port_c_scope_25110: {
                                                            j0 = *MP3.offset(Lidx2 as isize);
                                                            GB_AN = *(*CGlobals::CWF_Grouped_Atoms
                                                                .offset(gidx as isize))
                                                            .offset(Lidx2 as isize);
                                                            wan2 = *CGlobals::WhatSpecies
                                                                .offset(GB_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan2 as isize);
                                                            if GB_AN == GC_AN {
                                                                'port_c_scope_25117: {
                                                                    'port_c_scope_25118: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_25122: {
                                                                                'port_c_scope_25123: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_25127: {
                                                                                            *(*OLPgidx.offset((i0 + i) as isize))
                                                                                                .offset((j0 + j) as isize) = *(*(*(*Smo2
                                                                                                .offset(Lidx1 as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            *(*OLPgidx.offset((i0 + i + dim) as isize))
                                                                                                .offset((j0 + j + dim) as isize) = *(*(*(*Smo2
                                                                                                .offset(Lidx1 as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            *(*Hgidx.offset((i0 + i) as isize))
                                                                                                .offset((j0 + j) as isize) = *(*(*(*(*Hmo2
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Lidx1 as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            *(*Hgidx.offset((i0 + i + dim) as isize))
                                                                                                .offset((j0 + j + dim) as isize) = *(*(*(*(*Hmo2
                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                .offset(Lidx1 as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            *(*Hgidx.offset((i0 + i) as isize))
                                                                                                .offset((j0 + j + dim) as isize) = *(*(*(*(*Hmo2
                                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                                .offset(Lidx1 as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            *(*Hgidx.offset((j0 + j + dim) as isize))
                                                                                                .offset((i0 + i) as isize) = Port_conj(
                                                                                                *(*(*(*(*Hmo2.offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Lidx1 as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize),
                                                                                            );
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
                'port_c_scope_23989: {
                    p = 0 as ::core::ffi::c_int;
                    while p < dim2 {
                        'port_c_scope_24818: {
                            csum0 = Port_c(0.0f64, 0.0f64);
                            'port_c_scope_24820: {
                                i = 0 as ::core::ffi::c_int;
                                while i < dim2 {
                                    'port_c_scope_24997: {
                                        'port_c_scope_24998: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < dim2 {
                                                'port_c_scope_25002: {
                                                    csum0 = Port_cadd(
                                                        csum0,
                                                        Port_cmul(
                                                            Port_cmul(
                                                                *(*OLPgidx.offset(i as isize))
                                                                    .offset(j as isize),
                                                                Port_conj(*EVec.offset(
                                                                    (dim2 * p + i) as isize,
                                                                )),
                                                            ),
                                                            *EVec.offset((dim2 * p + j) as isize),
                                                        ),
                                                    );
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            ctmp = Port_rcadd(
                                1.0f64 / sqrt(fabs(csum0.r)),
                                Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                            );
                            'port_c_scope_24822: {
                                i = 0 as ::core::ffi::c_int;
                                while i < dim2 {
                                    'port_c_scope_24928: {
                                        *EVec.offset((dim2 * p + i) as isize) =
                                            Port_cmul(*EVec.offset((dim2 * p + i) as isize), ctmp);
                                    }
                                    i += 1;
                                }
                            }
                            csum0 = Port_c(0.0f64, 0.0f64);
                            'port_c_scope_24824: {
                                i = 0 as ::core::ffi::c_int;
                                while i < dim2 {
                                    'port_c_scope_24840: {
                                        'port_c_scope_24841: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < dim2 {
                                                'port_c_scope_24845: {
                                                    csum0 = Port_cadd(
                                                        csum0,
                                                        Port_cmul(
                                                            Port_cmul(
                                                                *(*Hgidx.offset(i as isize))
                                                                    .offset(j as isize),
                                                                Port_conj(*EVec.offset(
                                                                    (dim2 * p + i) as isize,
                                                                )),
                                                            ),
                                                            *EVec.offset((dim2 * p + j) as isize),
                                                        ),
                                                    );
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            *WI.offset(p as isize) = csum0.r;
                        }
                        p += 1;
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_24730: {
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
                        'port_c_scope_24735: {
                            p = 0 as ::core::ffi::c_int;
                            while p < dim2 {
                                'port_c_scope_24739: {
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
                let fresh17 = &raw mut *CGlobals::CWF_Guiding_MOs_NC.offset(gidx as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(*CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_23992: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                        'port_c_scope_24677: {
                            let fresh18 = &raw mut *(*CGlobals::CWF_Guiding_MOs_NC
                                .offset(gidx as isize))
                            .offset(i as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(dim2 as size_t),
                            ) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_23993: {
                    p = 0 as ::core::ffi::c_int;
                    while p < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                        'port_c_scope_24619: {
                            'port_c_scope_24620: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim2 {
                                    'port_c_scope_24624: {
                                        *(*(*CGlobals::CWF_Guiding_MOs_NC.offset(gidx as isize))
                                            .offset(p as isize))
                                        .offset(j as isize) = *EVec.offset((dim2 * p + j) as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        p += 1;
                    }
                }
                free(WI as *mut ::core::ffi::c_void);
                free(IWORK as *mut ::core::ffi::c_void);
                free(DMS as *mut ::core::ffi::c_void);
                free(DMS2 as *mut ::core::ffi::c_void);
                free(EVal as *mut ::core::ffi::c_void);
                free(EVec as *mut ::core::ffi::c_void);
                'port_c_scope_24000: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 {
                        'port_c_scope_24554: {
                            free(*OLPgidx.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(OLPgidx as *mut ::core::ffi::c_void);
                'port_c_scope_24002: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim2 {
                        'port_c_scope_24524: {
                            free(*Hgidx.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(Hgidx as *mut ::core::ffi::c_void);
                'port_c_scope_24004: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_24490: {
                            free(*RMI0.offset(Lidx as isize) as *mut ::core::ffi::c_void);
                        }
                        Lidx += 1;
                    }
                }
                free(RMI0 as *mut ::core::ffi::c_void);
                free(MP3 as *mut ::core::ffi::c_void);
                'port_c_scope_24007: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_24354: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                            'port_c_scope_24358: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_24373: {
                                        'port_c_scope_24374: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_24393: {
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
                'port_c_scope_24009: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_24190: {
                            'port_c_scope_24191: {
                                Lidx = 0 as ::core::ffi::c_int;
                                while Lidx
                                    < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                {
                                    'port_c_scope_24206: {
                                        GA_AN = *(*CGlobals::CWF_Grouped_Atoms
                                            .offset(gidx as isize))
                                        .offset(Lidx as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                        'port_c_scope_24210: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_24229: {
                                                    'port_c_scope_24230: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno1 {
                                                            'port_c_scope_24253: {
                                                                free(
                                                                    *(*(*(*DMmo2
                                                                        .offset(k as isize))
                                                                    .offset(Lidx as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*DMmo2.offset(k as isize))
                                                            .offset(Lidx as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        free(*(*DMmo2.offset(k as isize)).offset(Lidx as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    Lidx += 1;
                                }
                            }
                            free(*DMmo2.offset(k as isize) as *mut ::core::ffi::c_void);
                        }
                        k += 1;
                    }
                }
                free(DMmo2 as *mut ::core::ffi::c_void);
                'port_c_scope_24011: {
                    k = 0 as ::core::ffi::c_int;
                    while k < 3 as ::core::ffi::c_int {
                        'port_c_scope_24023: {
                            'port_c_scope_24024: {
                                Lidx = 0 as ::core::ffi::c_int;
                                while Lidx
                                    < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                {
                                    'port_c_scope_24040: {
                                        GA_AN = *(*CGlobals::CWF_Grouped_Atoms
                                            .offset(gidx as isize))
                                        .offset(Lidx as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                        'port_c_scope_24044: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_24063: {
                                                    'port_c_scope_24064: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno1 {
                                                            'port_c_scope_24088: {
                                                                free(
                                                                    *(*(*(*Hmo2
                                                                        .offset(k as isize))
                                                                    .offset(Lidx as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*Hmo2.offset(k as isize))
                                                            .offset(Lidx as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        free(*(*Hmo2.offset(k as isize)).offset(Lidx as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    Lidx += 1;
                                }
                            }
                            free(*Hmo2.offset(k as isize) as *mut ::core::ffi::c_void);
                        }
                        k += 1;
                    }
                }
                free(Hmo2 as *mut ::core::ffi::c_void);
            }
            gidx += 1;
        }
    }
    'port_c_scope_23778: {
        gidx = 0 as ::core::ffi::c_int;
        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
            'port_c_scope_23810: {
                dim2 = 0 as ::core::ffi::c_int;
                'port_c_scope_23812: {
                    Lidx = 0 as ::core::ffi::c_int;
                    while Lidx < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize) {
                        'port_c_scope_23866: {
                            GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                .offset(Lidx as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            dim2 += 2 as ::core::ffi::c_int
                                * *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                        }
                        Lidx += 1;
                    }
                }
                'port_c_scope_23813: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                        'port_c_scope_23817: {
                            MPI_Bcast(
                                (*(*CGlobals::CWF_Guiding_MOs_NC.offset(gidx as isize))
                                    .offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut dcomplex
                                    as *mut ::core::ffi::c_void,
                                dim2,
                                &raw mut CGlobals::ompi_mpi_c_double_complex
                                    as *mut ::core::ffi::c_void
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
pub unsafe extern "C" fn lapack_zheev(
    mut n0: ::core::ffi::c_int,
    mut A: *mut dcomplex,
    mut W: *mut ::core::ffi::c_double,
) {
    let mut name: *mut ::core::ffi::c_char =
        b"lapack_zheev\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut n: INTEGER = n0 as INTEGER;
    let mut LDA: INTEGER = n0 as INTEGER;
    let mut LWORK: INTEGER = 0;
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut INFO: INTEGER = 0;
    LWORK = 3 as INTEGER * n;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    zheev_(
        JOBZ,
        UPLO,
        &raw mut n,
        A,
        &raw mut LDA,
        W,
        WORK,
        &raw mut LWORK,
        RWORK,
        &raw mut INFO,
    );
    if INFO > 0 as ::core::ffi::c_int {
        'port_c_scope_25734: {
            printf(
                b"\n%s: error in zheev, info=%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_25707: {
            printf(
                b"%s: info=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn AllocateArrays_NonCol_QAO2() {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    CGlobals::QAO2_coes = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_31044: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_31048: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_31127: {
                        wan1 = 0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_31128: {
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    }
                }
                let fresh19 = &raw mut *CGlobals::QAO2_coes.offset(Gc_AN as isize);
                *fresh19 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                    (4 as ::core::ffi::c_int
                        * *CGlobals::Spe_Total_CNO.offset(wan1 as isize)
                        * *CGlobals::CWF_Num_predefined.offset(wan1 as isize))
                        as size_t,
                )) as *mut dcomplex;
                'port_c_scope_31051: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 4 as ::core::ffi::c_int
                        * *CGlobals::Spe_Total_CNO.offset(wan1 as isize)
                        * *CGlobals::CWF_Num_predefined.offset(wan1 as isize)
                    {
                        'port_c_scope_31055: {
                            *(*CGlobals::QAO2_coes.offset(Gc_AN as isize)).offset(i as isize) =
                                Complex(0.0f64, 0.0f64);
                        }
                        i += 1;
                    }
                }
            }
            Gc_AN += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn FreeArrays_NonCol_QAO2() {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    'port_c_scope_11457: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN < CGlobals::atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_11469: {
                free(*CGlobals::QAO2_coes.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Gc_AN += 1;
        }
    }
    free(CGlobals::QAO2_coes as *mut ::core::ffi::c_void);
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
        pub(super) static mut ompi_mpi_c_double_complex: ompi_predefined_datatype_t;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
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
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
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
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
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
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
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
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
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
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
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
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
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
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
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
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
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
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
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
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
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
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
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
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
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
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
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
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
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
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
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
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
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
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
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
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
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
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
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
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_cut: [::core::ffi::c_double; 30];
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
        pub(super) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1_DCLNO: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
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
    pub(super) static mut NBLK: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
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
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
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
    unsafe extern "C" {
        pub(super) static mut DM_func: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_MOs_NC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Coef_NC: *mut *mut *mut *mut *mut *mut dcomplex;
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
