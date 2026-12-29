// Original source: source/Band_DFT_Col_CWF.c.
// /**********************************************************************
//   Band_DFT_Col_CWF.c:
//
//      Band_DFT_Col_CWF.c is a subroutine to calculate closest Wannier
//      functions to a given set of orbials in the band calculation
//      based on the collinear DFT.
//
//   Log of Band_DFT_Col_CWF.c:
//
//      29/May/2023  Released by T. Ozaki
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn Get_OneD_HS_Col(
        set_flag: ::core::ffi::c_int,
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        My_NZeros: *mut ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn k_inversion(
        i: ::core::ffi::c_int,
        j: ::core::ffi::c_int,
        k: ::core::ffi::c_int,
        mi: ::core::ffi::c_int,
        mj: ::core::ffi::c_int,
        mk: ::core::ffi::c_int,
        ii: *mut ::core::ffi::c_int,
        ij: *mut ::core::ffi::c_int,
        ik: *mut ::core::ffi::c_int,
    );
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn Make_Comm_Worlds3(
        MPI_Curret_Comm_WD: MPI_Comm,
        myid0: ::core::ffi::c_int,
        numprocs0: ::core::ffi::c_int,
        new_numprocs0: ::core::ffi::c_int,
        MPI_New_Comm_WD: *mut MPI_Comm,
    );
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
    fn Port_crmul(_: dcomplex, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_rcadd(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
    fn Port_rcmul(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
    fn Port_rcsub(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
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
    fn AllocateArrays_Col_QAO();
    fn FreeArrays_Col_QAO();
    fn Calc_Hybrid_AO_Col(
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Calc_MO_in_Bulk_Col(
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Band_DFT_Col_CWF(
    mut SCF_iter: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut order_GA: *mut ::core::ffi::c_int,
    mut ko: *mut ::core::ffi::c_double,
    mut koS: *mut ::core::ffi::c_double,
    mut EIGEN: *mut *mut *mut ::core::ffi::c_double,
    mut H1: *mut ::core::ffi::c_double,
    mut S1: *mut ::core::ffi::c_double,
    mut CDM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut dcomplex,
    mut Ss: *mut dcomplex,
    mut Cs: *mut dcomplex,
    mut Hs: *mut dcomplex,
    mut k_op: *mut *mut *mut ::core::ffi::c_int,
    mut T_k_op: *mut ::core::ffi::c_int,
    mut T_k_ID: *mut *mut ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut myworld1: ::core::ffi::c_int,
    mut NPROCS_ID1: *mut ::core::ffi::c_int,
    mut Comm_World1: *mut ::core::ffi::c_int,
    mut NPROCS_WD1: *mut ::core::ffi::c_int,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut myworld2: ::core::ffi::c_int,
    mut NPROCS_ID2: *mut ::core::ffi::c_int,
    mut NPROCS_WD2: *mut ::core::ffi::c_int,
    mut Comm_World2: *mut ::core::ffi::c_int,
    mut Comm_World_StartID2: *mut ::core::ffi::c_int,
    mut MPI_CommWD2: *mut MPI_Comm,
    mut nkpath: ::core::ffi::c_int,
    mut n_perk: *mut ::core::ffi::c_int,
    mut kpath: *mut *mut *mut ::core::ffi::c_double,
    mut kname: *mut *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut MinN: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut lmax: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut RnB: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut loop_num: ::core::ffi::c_int = 0;
    let mut ns: ::core::ffi::c_int = 0;
    let mut ne: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut num_kloop0: ::core::ffi::c_int = 0;
    let mut max_num_kloop0: ::core::ffi::c_int = 0;
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut Fkw: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut sum_weights: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut weight: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut eig: ::core::ffi::c_double = 0.;
    let mut kw: ::core::ffi::c_double = 0.;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut AcP: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut all_knum: ::core::ffi::c_int = 0;
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut BM: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut BK: ::core::ffi::c_int = 0;
    let mut u2: ::core::ffi::c_double = 0.;
    let mut v2: ::core::ffi::c_double = 0.;
    let mut uv: ::core::ffi::c_double = 0.;
    let mut vu: ::core::ffi::c_double = 0.;
    let mut out0: ::core::ffi::c_double = 0.;
    let mut out1: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut d4: ::core::ffi::c_double = 0.;
    let mut ReA: ::core::ffi::c_double = 0.;
    let mut ImA: ::core::ffi::c_double = 0.;
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut Resum: ::core::ffi::c_double = 0.;
    let mut ResumE: ::core::ffi::c_double = 0.;
    let mut Redum: ::core::ffi::c_double = 0.;
    let mut Redum2: ::core::ffi::c_double = 0.;
    let mut Imsum: ::core::ffi::c_double = 0.;
    let mut ImsumE: ::core::ffi::c_double = 0.;
    let mut Imdum: ::core::ffi::c_double = 0.;
    let mut Imdum2: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Stime0: ::core::ffi::c_double = 0.;
    let mut Etime0: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut x_cut: ::core::ffi::c_double = 60.0f64;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut file_EV: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut parallel_mode: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut Num_Comm_World2: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut time8: ::core::ffi::c_double = 0.;
    let mut time9: ::core::ffi::c_double = 0.;
    let mut time10: ::core::ffi::c_double = 0.;
    let mut time11: ::core::ffi::c_double = 0.;
    let mut time12: ::core::ffi::c_double = 0.;
    let mut time81: ::core::ffi::c_double = 0.;
    let mut time82: ::core::ffi::c_double = 0.;
    let mut time83: ::core::ffi::c_double = 0.;
    let mut time84: ::core::ffi::c_double = 0.;
    let mut time85: ::core::ffi::c_double = 0.;
    let mut time51: ::core::ffi::c_double = 0.;
    let mut time11A: ::core::ffi::c_double = 0.;
    let mut time11B: ::core::ffi::c_double = 0.;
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
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    let mut LOCr: ::core::ffi::c_int = 0;
    let mut LOCc: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_int = 0;
    let mut irow: ::core::ffi::c_int = 0;
    let mut icol: ::core::ffi::c_int = 0;
    let mut mC_spin_i1: ::core::ffi::c_double = 0.;
    let mut C_spin_i1: ::core::ffi::c_double = 0.;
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
    let mut ReEVec0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ImEVec0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ReEVec1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ImEVec1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Full_EVec: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    CGlobals::DM_func = 0.0f64;
    'port_c_scope_11314: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_33867: {
                'port_c_scope_33868: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::TNum_CWFs {
                        'port_c_scope_33872: {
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
    dtime(&raw mut TStime);
    time1 = 0.0f64;
    time2 = 0.0f64;
    time3 = 0.0f64;
    time4 = 0.0f64;
    time5 = 0.0f64;
    time6 = 0.0f64;
    time7 = 0.0f64;
    time8 = 0.0f64;
    time9 = 0.0f64;
    time10 = 0.0f64;
    time11 = 0.0f64;
    time12 = 0.0f64;
    time81 = 0.0f64;
    time82 = 0.0f64;
    time83 = 0.0f64;
    time84 = 0.0f64;
    time85 = 0.0f64;
    time51 = 0.0f64;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    Num_Comm_World1 = SpinP_switch + 1 as ::core::ffi::c_int;
    if myid0 == 0 as ::core::ffi::c_int {
        'port_c_scope_33751: {
            printf(
                b"\n<Calculation of Closest Wannier Functions>\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_33675: {
            AllocateArrays_Col_QAO();
            time1 = Calc_Hybrid_AO_Col(CntOLP, nh, CDM);
        }
    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
        'port_c_scope_33678: {
            time1 = Calc_MO_in_Bulk_Col(CntOLP, nh, CGlobals::ParDM);
        }
    }
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11344: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_33644: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    TZ = 0.0f64;
    'port_c_scope_11346: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_33609: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_33360: {
            'port_c_scope_33386: {
                i = n;
                while 1 as ::core::ffi::c_int <= i {
                    e = *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(i as isize)
                        - CGlobals::ChemP;
                    out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
                    if e < out1 {
                        break;
                    }
                    i -= 1;
                }
            }
            MaxN = i;
            'port_c_scope_33388: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    e = *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(i as isize)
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
                'port_c_scope_33465: {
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
                'port_c_scope_33432: {
                    if myid0 == Host_ID {
                        'port_c_scope_33444: {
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
                'port_c_scope_33396: {
                    if myid0 == Host_ID {
                        'port_c_scope_33410: {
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
        'port_c_scope_33363: {
            CGlobals::TNum_PAOs = n;
            MinN = 1 as ::core::ffi::c_int;
            MaxN = n;
            CGlobals::Num_KS_states_CWF = MaxN;
        }
    }
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    ReEVec0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11352: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_33281: {
                let fresh0 = &raw mut *ReEVec0.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ImEVec0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11354: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_33233: {
                let fresh1 = &raw mut *ImEVec0.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ReEVec1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11356: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_33185: {
                let fresh2 = &raw mut *ReEVec1.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ImEVec1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11358: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_33137: {
                let fresh3 = &raw mut *ImEVec1.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_11359: {
        i = 0 as ::core::ffi::c_int;
        while i < knum_i {
            'port_c_scope_33082: {
                'port_c_scope_33083: {
                    j = 0 as ::core::ffi::c_int;
                    while j < knum_j {
                        'port_c_scope_33087: {
                            'port_c_scope_33088: {
                                k = 0 as ::core::ffi::c_int;
                                while k < knum_k {
                                    'port_c_scope_33092: {
                                        *(*(*k_op.offset(i as isize)).offset(j as isize))
                                            .offset(k as isize) = -(999 as ::core::ffi::c_int);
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
    'port_c_scope_11360: {
        i = 0 as ::core::ffi::c_int;
        while i < knum_i {
            'port_c_scope_32935: {
                'port_c_scope_32936: {
                    j = 0 as ::core::ffi::c_int;
                    while j < knum_j {
                        'port_c_scope_32940: {
                            'port_c_scope_32941: {
                                k = 0 as ::core::ffi::c_int;
                                while k < knum_k {
                                    'port_c_scope_32945: {
                                        if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                            .offset(k as isize)
                                            == -(999 as ::core::ffi::c_int)
                                        {
                                            'port_c_scope_32948: {
                                                k_inversion(
                                                    i,
                                                    j,
                                                    k,
                                                    knum_i,
                                                    knum_j,
                                                    knum_k,
                                                    &raw mut ii,
                                                    &raw mut ij,
                                                    &raw mut ik,
                                                );
                                                if i == ii && j == ij && k == ik {
                                                    'port_c_scope_32952: {
                                                        *(*(*k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_32953: {
                                                        *(*(*k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) =
                                                            2 as ::core::ffi::c_int;
                                                        *(*(*k_op.offset(ii as isize))
                                                            .offset(ij as isize))
                                                        .offset(ik as isize) =
                                                            0 as ::core::ffi::c_int;
                                                    }
                                                }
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
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_11362: {
        i = 0 as ::core::ffi::c_int;
        while i < knum_i {
            'port_c_scope_32873: {
                'port_c_scope_32874: {
                    j = 0 as ::core::ffi::c_int;
                    while j < knum_j {
                        'port_c_scope_32878: {
                            'port_c_scope_32879: {
                                k = 0 as ::core::ffi::c_int;
                                while k < knum_k {
                                    'port_c_scope_32883: {
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                        {
                                            'port_c_scope_32886: {
                                                T_knum += 1;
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
    if CGlobals::way_of_kpoint == 1 as ::core::ffi::c_int {
        'port_c_scope_31275: {
            'port_c_scope_32124: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_32815: {
                        'port_c_scope_32816: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_32820: {
                                    'port_c_scope_32821: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_32825: {
                                                *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize) =
                                                    -(999 as ::core::ffi::c_int);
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
            'port_c_scope_32125: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_32655: {
                        'port_c_scope_32656: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_32660: {
                                    'port_c_scope_32661: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_32665: {
                                                if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_32668: {
                                                        k_inversion(
                                                            i,
                                                            j,
                                                            k,
                                                            knum_i,
                                                            knum_j,
                                                            knum_k,
                                                            &raw mut ii,
                                                            &raw mut ij,
                                                            &raw mut ik,
                                                        );
                                                        if i == ii && j == ij && k == ik {
                                                            'port_c_scope_32672: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_32673: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    2 as ::core::ffi::c_int;
                                                                *(*(*k_op.offset(ii as isize))
                                                                    .offset(ij as isize))
                                                                .offset(ik as isize) =
                                                                    0 as ::core::ffi::c_int;
                                                            }
                                                        }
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
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_32127: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_32593: {
                        'port_c_scope_32594: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_32598: {
                                    'port_c_scope_32599: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_32603: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_32606: {
                                                        T_knum += 1;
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
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_32129: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_32393: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = -0.5f64
                                + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64 * knum_i as ::core::ffi::c_double);
                        }
                        'port_c_scope_32395: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_32399: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = -0.5f64
                                            + (2.0f64 * j as ::core::ffi::c_double + 1.0f64)
                                                / (2.0f64 * knum_j as ::core::ffi::c_double);
                                    }
                                    'port_c_scope_32401: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_32405: {
                                                if knum_k == 1 as ::core::ffi::c_int {
                                                    k3 = 0.0f64;
                                                } else {
                                                    k3 = -0.5f64
                                                        + (2.0f64 * k as ::core::ffi::c_double
                                                            + 1.0f64)
                                                            / (2.0f64
                                                                * knum_k as ::core::ffi::c_double);
                                                }
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_32409: {
                                                        *T_KGrids1.offset(T_knum as isize) = k1;
                                                        *T_KGrids2.offset(T_knum as isize) = k2;
                                                        *T_KGrids3.offset(T_knum as isize) = k3;
                                                        *T_k_op.offset(T_knum as isize) =
                                                            *(*(*k_op.offset(i as isize))
                                                                .offset(j as isize))
                                                            .offset(k as isize);
                                                        T_knum += 1;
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
            if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_32132: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_32135: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_32317: {
                                if knum_i == 1 as ::core::ffi::c_int {
                                    k1 = 0.0f64;
                                } else {
                                    k1 = -0.5f64
                                        + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64 * knum_i as ::core::ffi::c_double);
                                }
                                printf(b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char, k1);
                                fflush(CGlobals::stdout);
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    printf(b" KGrids2: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_32140: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_32239: {
                                if knum_j == 1 as ::core::ffi::c_int {
                                    k2 = 0.0f64;
                                } else {
                                    k2 = -0.5f64
                                        + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64 * knum_j as ::core::ffi::c_double);
                                }
                                printf(b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char, k2);
                                fflush(CGlobals::stdout);
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    printf(b" KGrids3: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_32145: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_32161: {
                                if knum_k == 1 as ::core::ffi::c_int {
                                    k3 = 0.0f64;
                                } else {
                                    k3 = -0.5f64
                                        + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64 * knum_k as ::core::ffi::c_double);
                                }
                                printf(b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char, k3);
                                fflush(CGlobals::stdout);
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                }
            }
        }
    } else if CGlobals::way_of_kpoint == 2 as ::core::ffi::c_int {
        'port_c_scope_31278: {
            T_knum = CGlobals::num_non_eq_kpt;
            'port_c_scope_32052: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::num_non_eq_kpt {
                    'port_c_scope_32056: {
                        *T_KGrids1.offset(k as isize) = *CGlobals::NE_KGrids1.offset(k as isize);
                        *T_KGrids2.offset(k as isize) = *CGlobals::NE_KGrids2.offset(k as isize);
                        *T_KGrids3.offset(k as isize) = *CGlobals::NE_KGrids3.offset(k as isize);
                        *T_k_op.offset(k as isize) = *CGlobals::NE_T_k_op.offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    } else if CGlobals::way_of_kpoint == 3 as ::core::ffi::c_int {
        'port_c_scope_31281: {
            'port_c_scope_31282: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_31996: {
                        'port_c_scope_31997: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_32001: {
                                    'port_c_scope_32002: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_32006: {
                                                *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize) =
                                                    -(999 as ::core::ffi::c_int);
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
            'port_c_scope_31283: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_31760: {
                        'port_c_scope_31761: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_31765: {
                                    'port_c_scope_31766: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_31770: {
                                                if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_31773: {
                                                        if i == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * i == knum_i
                                                        {
                                                            'port_c_scope_31927: {
                                                                ii = i;
                                                            }
                                                        } else {
                                                            'port_c_scope_31928: {
                                                                ii = knum_i - i;
                                                            }
                                                        }
                                                        if j == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * j == knum_j
                                                        {
                                                            'port_c_scope_31900: {
                                                                ij = j;
                                                            }
                                                        } else {
                                                            'port_c_scope_31901: {
                                                                ij = knum_j - j;
                                                            }
                                                        }
                                                        if k == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * k == knum_k
                                                        {
                                                            'port_c_scope_31873: {
                                                                ik = k;
                                                            }
                                                        } else {
                                                            'port_c_scope_31874: {
                                                                ik = knum_k - k;
                                                            }
                                                        }
                                                        if (i == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * i
                                                                == knum_i)
                                                            && (j == 0 as ::core::ffi::c_int
                                                                || 2 as ::core::ffi::c_int * j
                                                                    == knum_j)
                                                            && (k == 0 as ::core::ffi::c_int
                                                                || 2 as ::core::ffi::c_int * k
                                                                    == knum_k)
                                                        {
                                                            'port_c_scope_31779: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_31780: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    2 as ::core::ffi::c_int;
                                                                *(*(*k_op.offset(ii as isize))
                                                                    .offset(ij as isize))
                                                                .offset(ik as isize) =
                                                                    0 as ::core::ffi::c_int;
                                                            }
                                                        }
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
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_31285: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_31698: {
                        'port_c_scope_31699: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_31703: {
                                    'port_c_scope_31704: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_31708: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_31711: {
                                                        T_knum += 1;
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
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_31287: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_31525: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = i as ::core::ffi::c_double / knum_i as ::core::ffi::c_double;
                        }
                        'port_c_scope_31527: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_31531: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = j as ::core::ffi::c_double
                                            / knum_j as ::core::ffi::c_double;
                                    }
                                    'port_c_scope_31533: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_31537: {
                                                if knum_k == 1 as ::core::ffi::c_int {
                                                    k3 = 0.0f64;
                                                } else {
                                                    k3 = k as ::core::ffi::c_double
                                                        / knum_k as ::core::ffi::c_double;
                                                }
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_31541: {
                                                        *T_KGrids1.offset(T_knum as isize) = k1;
                                                        *T_KGrids2.offset(T_knum as isize) = k2;
                                                        *T_KGrids3.offset(T_knum as isize) = k3;
                                                        *T_k_op.offset(T_knum as isize) =
                                                            *(*(*k_op.offset(i as isize))
                                                                .offset(j as isize))
                                                            .offset(k as isize);
                                                        T_knum += 1;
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
            if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_31290: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_31293: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_31458: {
                                if knum_i == 1 as ::core::ffi::c_int {
                                    k1 = 0.0f64;
                                } else {
                                    k1 = i as ::core::ffi::c_double
                                        / knum_i as ::core::ffi::c_double;
                                }
                                printf(b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char, k1);
                                fflush(CGlobals::stdout);
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    printf(b" KGrids2: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_31298: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_31389: {
                                if knum_j == 1 as ::core::ffi::c_int {
                                    k2 = 0.0f64;
                                } else {
                                    k2 = i as ::core::ffi::c_double
                                        / knum_j as ::core::ffi::c_double;
                                }
                                printf(b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char, k2);
                                fflush(CGlobals::stdout);
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    printf(b" KGrids3: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_31303: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_31319: {
                                if knum_k == 1 as ::core::ffi::c_int {
                                    k3 = 0.0f64;
                                } else {
                                    k3 = i as ::core::ffi::c_double
                                        / knum_k as ::core::ffi::c_double;
                                }
                                printf(b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char, k3);
                                fflush(CGlobals::stdout);
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    sum_weights = 0.0f64;
    'port_c_scope_11365: {
        k = 0 as ::core::ffi::c_int;
        while k < T_knum {
            'port_c_scope_31252: {
                sum_weights += *T_k_op.offset(k as isize) as ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    if numprocs1 < T_knum {
        'port_c_scope_30953: {
            parallel_mode = 0 as ::core::ffi::c_int;
            'port_c_scope_31030: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_31138: {
                        tmp = T_knum as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
                        S_knum = (ID as ::core::ffi::c_double * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int;
                        E_knum = ((ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        if ID == numprocs1 - 1 as ::core::ffi::c_int {
                            E_knum = T_knum - 1 as ::core::ffi::c_int;
                        }
                        if E_knum < 0 as ::core::ffi::c_int {
                            E_knum = 0 as ::core::ffi::c_int;
                        }
                        'port_c_scope_31144: {
                            k = S_knum;
                            while k <= E_knum {
                                'port_c_scope_31148: {
                                    *(*T_k_ID.offset(myworld1 as isize)).offset(k as isize) = ID;
                                }
                                k += 1;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tmp = T_knum as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            S_knum = (myid1 as ::core::ffi::c_double * (tmp + 1.0e-12f64)) as ::core::ffi::c_int;
            E_knum = ((myid1 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                * (tmp + 1.0e-12f64)) as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int;
            if myid1 == numprocs1 - 1 as ::core::ffi::c_int {
                E_knum = T_knum - 1 as ::core::ffi::c_int;
            }
            if E_knum < 0 as ::core::ffi::c_int {
                E_knum = 0 as ::core::ffi::c_int;
            }
            num_kloop0 = E_knum - S_knum + 1 as ::core::ffi::c_int;
            MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
        }
    } else {
        'port_c_scope_30954: {
            parallel_mode = 1 as ::core::ffi::c_int;
            num_kloop0 = 1 as ::core::ffi::c_int;
            Num_Comm_World2 = T_knum;
            MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
            S_knum = myworld2;
            'port_c_scope_30961: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_30965: {
                        *(*T_k_ID.offset(myworld1 as isize)).offset(k as isize) =
                            *Comm_World_StartID2.offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    }
    MPI_Allreduce(
        &raw mut num_kloop0 as *const ::core::ffi::c_void,
        &raw mut max_num_kloop0 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    Num_Snd_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    Num_Rcv_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    if numprocs2 <= n {
        'port_c_scope_30713: {
            av_num = n as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            'port_c_scope_30781: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs2 {
                    'port_c_scope_30803: {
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
            *ie1.offset((numprocs2 - 1 as ::core::ffi::c_int) as isize) = n;
        }
    } else {
        'port_c_scope_30714: {
            'port_c_scope_30715: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_30749: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_30716: {
                ID = n;
                while ID < numprocs2 {
                    'port_c_scope_30720: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    if numprocs2 <= MaxN {
        'port_c_scope_30564: {
            av_num = MaxN as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            'port_c_scope_30632: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs2 {
                    'port_c_scope_30654: {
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
            *ie2.offset((numprocs2 - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_30565: {
            'port_c_scope_30566: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_30600: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_30567: {
                ID = MaxN;
                while ID < numprocs2 {
                    'port_c_scope_30571: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_11376: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_30538: {
                *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_11377: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows {
            'port_c_scope_30423: {
                ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                    + i % CGlobals::nblk
                    + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows * CGlobals::nblk
                    + 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_30426: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs2 {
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
    'port_c_scope_11378: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_30296: {
                IDS = (myid2 + ID) % numprocs2;
                IDR = (myid2 - ID + numprocs2) % numprocs2;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_30301: {
                        MPI_Isend(
                            Num_Snd_EV.offset(IDS as isize) as *mut ::core::ffi::c_int
                                as *const ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            IDS,
                            999 as ::core::ffi::c_int,
                            *MPI_CommWD2.offset(myworld2 as isize),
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
                            *MPI_CommWD2.offset(myworld2 as isize),
                            &raw mut stat,
                        );
                        MPI_Wait(&raw mut request, &raw mut stat);
                    }
                } else {
                    'port_c_scope_30302: {
                        *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                    }
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
    Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
    'port_c_scope_11381: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_30240: {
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
        'port_c_scope_30131: {
            Full_EVec = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(MaxN as size_t)
                    .wrapping_mul(n as size_t),
            ) as *mut dcomplex;
        }
    } else {
        'port_c_scope_30132: {
            Full_EVec =
                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(1 as size_t))
                    as *mut dcomplex;
        }
    }
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_29859: {
            PrintMemory(
                b"Band_DFT_Col: My_NZeros\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: SP_NZeros\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: SP_Atoms\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: is1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: ie1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: is2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: ie2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: Num_Rcv_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: index_Snd_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: index_Snd_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: EVec_Snd\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize)
                    .wrapping_mul(2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: index_Rcv_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: index_Rcv_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_Col: EVec_Rcv\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize)
                    .wrapping_mul(2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    if numprocs0 == 1 as ::core::ffi::c_int && SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_29766: {
            'port_c_scope_29818: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_29822: {
                        *(*T_k_ID.offset(1 as ::core::ffi::c_int as isize)).offset(k as isize) =
                            *(*T_k_ID.offset(0 as ::core::ffi::c_int as isize)).offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    } else {
        'port_c_scope_29767: {
            'port_c_scope_29768: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_29772: {
                        ID = *Comm_World_StartID1.offset(spin as isize);
                        MPI_Bcast(
                            (*T_k_ID.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int
                                as *mut ::core::ffi::c_void,
                            T_knum,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                    spin += 1;
                }
            }
        }
    }
    if CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_29722: {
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
    spin = myworld1;
    Calc_CWF_Band_Col(
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        spin,
        kloop,
        knum_i,
        knum_j,
        knum_k,
        T_KGrids1,
        T_KGrids2,
        T_KGrids3,
        sum_weights,
        0.0f64,
        myid0,
        numprocs0,
        myid1,
        numprocs1,
        myid2,
        numprocs2,
        myworld1,
        myworld2,
        is2,
        ie2,
        MP,
        n,
        MinN,
        MaxN,
        CGlobals::TNum_CWFs,
        MPI_CommWD1,
        Comm_World_StartID1,
        MPI_CommWD2,
        Comm_World_StartID2,
        CntOLP,
        EIGEN,
        EVec1,
        Full_EVec,
        nkpath,
        n_perk,
        kpath,
        kname,
        S1,
        order_GA,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        CntOLP,
        S1,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    loop {
        if SpinP_switch == 0 as ::core::ffi::c_int {
            'port_c_scope_26178: {
                size_H1 = Get_OneD_HS_Col(
                    1 as ::core::ffi::c_int,
                    *nh.offset(0 as ::core::ffi::c_int as isize),
                    H1,
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
            }
        } else if (1 as ::core::ffi::c_int) < numprocs0 {
            'port_c_scope_26181: {
                size_H1 = Get_OneD_HS_Col(
                    1 as ::core::ffi::c_int,
                    *nh.offset(0 as ::core::ffi::c_int as isize),
                    H1,
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
                size_H1 = Get_OneD_HS_Col(
                    1 as ::core::ffi::c_int,
                    *nh.offset(1 as ::core::ffi::c_int as isize),
                    CDM1,
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
                if myworld1 != 0 {
                    'port_c_scope_26214: {
                        'port_c_scope_26215: {
                            i = 0 as ::core::ffi::c_int;
                            while i < size_H1 {
                                'port_c_scope_26219: {
                                    *H1.offset(i as isize) = *CDM1.offset(i as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
        } else {
            'port_c_scope_26182: {
                size_H1 = Get_OneD_HS_Col(
                    1 as ::core::ffi::c_int,
                    *nh.offset(spin as isize),
                    H1,
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
            }
        }
        kloop0 = 0 as ::core::ffi::c_int;
        loop {
            'port_c_scope_26333: {
                if kloop0 < num_kloop0 {
                    'port_c_scope_26468: {
                        kloop = S_knum + kloop0;
                        k1 = *T_KGrids1.offset(kloop as isize);
                        k2 = *T_KGrids2.offset(kloop as isize);
                        k3 = *T_KGrids3.offset(kloop as isize);
                        'port_c_scope_26474: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows {
                                'port_c_scope_29492: {
                                    'port_c_scope_29493: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::na_cols {
                                            'port_c_scope_29497: {
                                                (*Cs.offset(
                                                    (j * CGlobals::na_rows + i) as isize,
                                                ))
                                                .r = 0.0f64;
                                                (*Cs.offset(
                                                    (j * CGlobals::na_rows + i) as isize,
                                                ))
                                                .i = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_26475: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows {
                                'port_c_scope_29437: {
                                    'port_c_scope_29438: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::na_cols {
                                            'port_c_scope_29442: {
                                                (*Hs.offset(
                                                    (j * CGlobals::na_rows + i) as isize,
                                                ))
                                                .r = 0.0f64;
                                                (*Hs.offset(
                                                    (j * CGlobals::na_rows + i) as isize,
                                                ))
                                                .i = 0.0f64;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_26477: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_28871: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_28876: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_28880: {
                                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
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
                                                'port_c_scope_28892: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_28896: {
                                                            ig = Anum + i;
                                                            brow = (ig - 1 as ::core::ffi::c_int)
                                                                / CGlobals::nblk;
                                                            prow = brow % CGlobals::np_rows;
                                                            'port_c_scope_28900: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_28904: {
                                                                        jg = Bnum + j;
                                                                        bcol = (jg - 1
                                                                            as ::core::ffi::c_int)
                                                                            / CGlobals::nblk;
                                                                        pcol = bcol
                                                                            % CGlobals::np_cols;
                                                                        if CGlobals::my_prow == prow
                                                                            && CGlobals::my_pcol
                                                                                == pcol
                                                                        {
                                                                            'port_c_scope_28913: {
                                                                                il = (brow / CGlobals::np_rows + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                    + 1 as ::core::ffi::c_int;
                                                                                jl = (bcol / CGlobals::np_cols + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                    + 1 as ::core::ffi::c_int;
                                                                                if (CGlobals::my_prow
                                                                                    + CGlobals::np_rows)
                                                                                    % CGlobals::np_rows
                                                                                    >= brow
                                                                                        % CGlobals::np_rows
                                                                                {
                                                                                    'port_c_scope_29084: {
                                                                                        if CGlobals::my_prow
                                                                                            == prow
                                                                                        {
                                                                                            'port_c_scope_29095: {
                                                                                                il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                            }
                                                                                        }
                                                                                        il = il
                                                                                            - CGlobals::nblk;
                                                                                    }
                                                                                }
                                                                                if (CGlobals::my_pcol
                                                                                    + CGlobals::np_cols)
                                                                                    % CGlobals::np_cols
                                                                                    >= bcol
                                                                                        % CGlobals::np_cols
                                                                                {
                                                                                    'port_c_scope_29035: {
                                                                                        if CGlobals::my_pcol
                                                                                            == pcol
                                                                                        {
                                                                                            'port_c_scope_29046: {
                                                                                                jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                            }
                                                                                        }
                                                                                        jl = jl
                                                                                            - CGlobals::nblk;
                                                                                    }
                                                                                }
                                                                                (*Cs
                                                                                    .offset(
                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .r += *S1.offset(k as isize) * co;
                                                                                (*Cs
                                                                                    .offset(
                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .i += *S1.offset(k as isize) * si;
                                                                                (*Hs
                                                                                    .offset(
                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .r += *H1.offset(k as isize) * co;
                                                                                (*Hs
                                                                                    .offset(
                                                                                        ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .i += *H1.offset(k as isize) * si;
                                                                            }
                                                                        }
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
                                            LB_AN += 1;
                                        }
                                    }
                                }
                                AN += 1;
                            }
                        }
                        MPI_Comm_split(
                            *MPI_CommWD2.offset(myworld2 as isize),
                            CGlobals::my_pcol,
                            CGlobals::my_prow,
                            &raw mut mpi_comm_rows,
                        );
                        MPI_Comm_split(
                            *MPI_CommWD2.offset(myworld2 as isize),
                            CGlobals::my_prow,
                            CGlobals::my_pcol,
                            &raw mut mpi_comm_cols,
                        );
                        mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
                        mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
                        if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                            'port_c_scope_28742: {
                                solve_evp_complex_(
                                    &raw mut n,
                                    &raw mut n,
                                    Cs,
                                    &raw mut CGlobals::na_rows,
                                    ko.offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    Ss,
                                    &raw mut CGlobals::na_rows,
                                    &raw mut CGlobals::nblk,
                                    &raw mut mpi_comm_rows_int,
                                    &raw mut mpi_comm_cols_int,
                                );
                            }
                        } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                            'port_c_scope_28745: {
                                let mut mpiworld: ::core::ffi::c_int = 0;
                                mpiworld = MPI_Comm_c2f(*MPI_CommWD2.offset(myworld2 as isize));
                                elpa_solve_evp_complex_2stage_double_impl_(
                                    &raw mut n,
                                    &raw mut n,
                                    Cs,
                                    &raw mut CGlobals::na_rows,
                                    ko.offset(1 as ::core::ffi::c_int as isize)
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
                        if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                            'port_c_scope_28654: {
                                printf(
                                    b" myid0=%2d spin=%2d kloop %2d  k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    myid0,
                                    spin,
                                    kloop,
                                    *T_KGrids1.offset(kloop as isize),
                                    *T_KGrids2.offset(kloop as isize),
                                    *T_KGrids3.offset(kloop as isize),
                                );
                                'port_c_scope_28656: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= n {
                                        'port_c_scope_28660: {
                                            printf(
                                                b"  Eigenvalues of OLP  %2d  %15.12f\n\0"
                                                    as *const u8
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
                        'port_c_scope_26488: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_28607: {
                                    if *ko.offset(l as isize) < 0.0f64 {
                                        *ko.offset(l as isize) = 1.0e-10f64;
                                    }
                                    *koS.offset(l as isize) = *ko.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                        'port_c_scope_26489: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                *ko.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                                l += 1;
                            }
                        }
                        'port_c_scope_26490: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows {
                                'port_c_scope_28446: {
                                    'port_c_scope_28447: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::na_cols {
                                            'port_c_scope_28451: {
                                                jg = CGlobals::np_cols
                                                    * CGlobals::nblk
                                                    * (j / CGlobals::nblk)
                                                    + j % CGlobals::nblk
                                                    + (CGlobals::np_cols + CGlobals::my_pcol)
                                                        % CGlobals::np_cols
                                                        * CGlobals::nblk
                                                    + 1 as ::core::ffi::c_int;
                                                (*Ss.offset(
                                                    (j * CGlobals::na_rows + i) as isize,
                                                ))
                                                .r = (*Ss
                                                    .offset((j * CGlobals::na_rows + i) as isize))
                                                .r * *ko.offset(jg as isize);
                                                (*Ss.offset(
                                                    (j * CGlobals::na_rows + i) as isize,
                                                ))
                                                .i = (*Ss
                                                    .offset((j * CGlobals::na_rows + i) as isize))
                                                .i * *ko.offset(jg as isize);
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_26491: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                                'port_c_scope_28411: {
                                    (*Cs.offset(i as isize)).r = 0.0f64;
                                    (*Cs.offset(i as isize)).i = 0.0f64;
                                }
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt2,
                            b"A\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        pzgemm_(
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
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
                        'port_c_scope_26494: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                'port_c_scope_28327: {
                                    (*Hs.offset(i as isize)).r = 0.0f64;
                                    (*Hs.offset(i as isize)).i = 0.0f64;
                                }
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt2,
                            b"C\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        pzgemm_(
                            b"C\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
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
                            *MPI_CommWD2.offset(myworld2 as isize),
                            CGlobals::my_pcol,
                            CGlobals::my_prow,
                            &raw mut mpi_comm_rows,
                        );
                        MPI_Comm_split(
                            *MPI_CommWD2.offset(myworld2 as isize),
                            CGlobals::my_prow,
                            CGlobals::my_pcol,
                            &raw mut mpi_comm_cols,
                        );
                        mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
                        mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
                        if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                            'port_c_scope_28122: {
                                solve_evp_complex_(
                                    &raw mut n,
                                    &raw mut MaxN,
                                    Hs,
                                    &raw mut CGlobals::na_rows,
                                    ko.offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    Cs,
                                    &raw mut CGlobals::na_rows,
                                    &raw mut CGlobals::nblk,
                                    &raw mut mpi_comm_rows_int,
                                    &raw mut mpi_comm_cols_int,
                                );
                            }
                        } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                            'port_c_scope_28125: {
                                let mut mpiworld: ::core::ffi::c_int = 0;
                                mpiworld = MPI_Comm_c2f(*MPI_CommWD2.offset(myworld2 as isize));
                                elpa_solve_evp_complex_2stage_double_impl_(
                                    &raw mut n,
                                    &raw mut MaxN,
                                    Hs,
                                    &raw mut CGlobals::na_rows,
                                    ko.offset(1 as ::core::ffi::c_int as isize)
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
                        'port_c_scope_26507: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= MaxN {
                                'port_c_scope_28062: {
                                    *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                                        .offset(l as isize) = *ko.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                        if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                            && 0 as ::core::ffi::c_int <= kloop
                        {
                            'port_c_scope_27932: {
                                printf(
                                    b" myid0=%2d spin=%2d kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    myid0,
                                    spin,
                                    kloop,
                                    *T_KGrids1.offset(kloop as isize),
                                    *T_KGrids2.offset(kloop as isize),
                                    *T_KGrids3.offset(kloop as isize),
                                );
                                'port_c_scope_27934: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= n {
                                        'port_c_scope_27938: {
                                            if SpinP_switch == 0 as ::core::ffi::c_int {
                                                printf(
                                                    b"  Eigenvalues of Kohn-Sham %2d %15.12f %15.12f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    i1,
                                                    *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(kloop as isize))
                                                        .offset(i1 as isize),
                                                    *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(kloop as isize))
                                                        .offset(i1 as isize),
                                                );
                                            } else {
                                                printf(
                                                    b"  Eigenvalues of Kohn-Sham %2d %15.12f %15.12f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    i1,
                                                    *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(kloop as isize))
                                                        .offset(i1 as isize),
                                                    *(*(*EIGEN.offset(1 as ::core::ffi::c_int as isize))
                                                        .offset(kloop as isize))
                                                        .offset(i1 as isize),
                                                );
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                        }
                        'port_c_scope_26510: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                'port_c_scope_27894: {
                                    (*Hs.offset(i as isize)).r = 0.0f64;
                                    (*Hs.offset(i as isize)).i = 0.0f64;
                                }
                                i += 1;
                            }
                        }
                        pzgemm_(
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut n,
                            &raw mut n,
                            &raw mut n,
                            &raw mut alpha,
                            Cs,
                            &raw mut ONE,
                            &raw mut ONE,
                            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                            Ss,
                            &raw mut ONE,
                            &raw mut ONE,
                            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                            &raw mut beta,
                            Hs,
                            &raw mut ONE,
                            &raw mut ONE,
                            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                        );
                        Cblacs_barrier(
                            CGlobals::ictxt2,
                            b"A\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        'port_c_scope_26513: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs2 {
                                'port_c_scope_27064: {
                                    IDS = (myid2 + ID) % numprocs2;
                                    IDR = (myid2 - ID + numprocs2) % numprocs2;
                                    k = 0 as ::core::ffi::c_int;
                                    'port_c_scope_27068: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::na_rows {
                                            'port_c_scope_27592: {
                                                ig = CGlobals::np_rows
                                                    * CGlobals::nblk
                                                    * (i / CGlobals::nblk)
                                                    + i % CGlobals::nblk
                                                    + (CGlobals::np_rows + CGlobals::my_prow)
                                                        % CGlobals::np_rows
                                                        * CGlobals::nblk
                                                    + 1 as ::core::ffi::c_int;
                                                if *is2.offset(IDS as isize) <= ig
                                                    && ig <= *ie2.offset(IDS as isize)
                                                {
                                                    'port_c_scope_27596: {
                                                        'port_c_scope_27597: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < CGlobals::na_cols {
                                                                'port_c_scope_27601: {
                                                                    jg = CGlobals::np_cols
                                                                        * CGlobals::nblk
                                                                        * (j / CGlobals::nblk)
                                                                        + j % CGlobals::nblk
                                                                        + (CGlobals::np_cols
                                                                            + CGlobals::my_pcol)
                                                                            % CGlobals::np_cols
                                                                            * CGlobals::nblk
                                                                        + 1 as ::core::ffi::c_int;
                                                                    *index_Snd_i
                                                                        .offset(k as isize) = ig;
                                                                    *index_Snd_j
                                                                        .offset(k as isize) = jg;
                                                                    *EVec_Snd.offset(
                                                                        (2 as ::core::ffi::c_int
                                                                            * k)
                                                                            as isize,
                                                                    ) = (*Hs.offset(
                                                                        (j * CGlobals::na_rows + i)
                                                                            as isize,
                                                                    ))
                                                                    .r;
                                                                    *EVec_Snd
                                                                        .offset(
                                                                            (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int)
                                                                                as isize,
                                                                        ) = (*Hs.offset((j * CGlobals::na_rows + i) as isize)).i;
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
                                        'port_c_scope_27192: {
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27546: {
                                                    MPI_Isend(
                                                        index_Snd_i as *const ::core::ffi::c_void,
                                                        *Num_Snd_EV.offset(IDS as isize),
                                                        &raw mut CGlobals::ompi_mpi_int
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        IDS,
                                                        999 as ::core::ffi::c_int,
                                                        *MPI_CommWD2.offset(myworld2 as isize),
                                                        &raw mut request,
                                                    );
                                                }
                                            }
                                            if *Num_Rcv_EV.offset(IDR as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27506: {
                                                    MPI_Recv(
                                                        index_Rcv_i as *mut ::core::ffi::c_void,
                                                        *Num_Rcv_EV.offset(IDR as isize),
                                                        &raw mut CGlobals::ompi_mpi_int
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        IDR,
                                                        999 as ::core::ffi::c_int,
                                                        *MPI_CommWD2.offset(myworld2 as isize),
                                                        &raw mut stat,
                                                    );
                                                }
                                            }
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27489: {
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                }
                                            }
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27449: {
                                                    MPI_Isend(
                                                        index_Snd_j as *const ::core::ffi::c_void,
                                                        *Num_Snd_EV.offset(IDS as isize),
                                                        &raw mut CGlobals::ompi_mpi_int
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        IDS,
                                                        999 as ::core::ffi::c_int,
                                                        *MPI_CommWD2.offset(myworld2 as isize),
                                                        &raw mut request,
                                                    );
                                                }
                                            }
                                            if *Num_Rcv_EV.offset(IDR as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27409: {
                                                    MPI_Recv(
                                                        index_Rcv_j as *mut ::core::ffi::c_void,
                                                        *Num_Rcv_EV.offset(IDR as isize),
                                                        &raw mut CGlobals::ompi_mpi_int
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        IDR,
                                                        999 as ::core::ffi::c_int,
                                                        *MPI_CommWD2.offset(myworld2 as isize),
                                                        &raw mut stat,
                                                    );
                                                }
                                            }
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27392: {
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                }
                                            }
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27349: {
                                                    MPI_Isend(
                                                        EVec_Snd as *const ::core::ffi::c_void,
                                                        *Num_Snd_EV.offset(IDS as isize)
                                                            * 2 as ::core::ffi::c_int,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        IDS,
                                                        999 as ::core::ffi::c_int,
                                                        *MPI_CommWD2.offset(myworld2 as isize),
                                                        &raw mut request,
                                                    );
                                                }
                                            }
                                            if *Num_Rcv_EV.offset(IDR as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27306: {
                                                    MPI_Recv(
                                                        EVec_Rcv as *mut ::core::ffi::c_void,
                                                        *Num_Rcv_EV.offset(IDR as isize)
                                                            * 2 as ::core::ffi::c_int,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        IDR,
                                                        999 as ::core::ffi::c_int,
                                                        *MPI_CommWD2.offset(myworld2 as isize),
                                                        &raw mut stat,
                                                    );
                                                }
                                            }
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_27286: {
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_27193: {
                                            'port_c_scope_27194: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *Num_Snd_EV.offset(IDS as isize) {
                                                    'port_c_scope_27198: {
                                                        *index_Rcv_i.offset(k as isize) =
                                                            *index_Snd_i.offset(k as isize);
                                                        *index_Rcv_j.offset(k as isize) =
                                                            *index_Snd_j.offset(k as isize);
                                                        *EVec_Rcv.offset(
                                                            (2 as ::core::ffi::c_int * k) as isize,
                                                        ) = *EVec_Snd.offset(
                                                            (2 as ::core::ffi::c_int * k) as isize,
                                                        );
                                                        *EVec_Rcv.offset(
                                                            (2 as ::core::ffi::c_int * k
                                                                + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) = *EVec_Snd.offset(
                                                            (2 as ::core::ffi::c_int * k
                                                                + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    }
                                    'port_c_scope_27070: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < *Num_Rcv_EV.offset(IDR as isize) {
                                            'port_c_scope_27091: {
                                                ig = *index_Rcv_i.offset(k as isize);
                                                jg = *index_Rcv_j.offset(k as isize);
                                                m = (ig - *is2.offset(myid2 as isize)) * n
                                                    + (jg - 1 as ::core::ffi::c_int);
                                                (*(*EVec1.offset(spin as isize))
                                                    .offset(m as isize))
                                                .r = *EVec_Rcv
                                                    .offset((2 as ::core::ffi::c_int * k) as isize);
                                                (*(*EVec1.offset(spin as isize))
                                                    .offset(m as isize))
                                                .i = *EVec_Rcv.offset(
                                                    (2 as ::core::ffi::c_int * k
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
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
                            'port_c_scope_26516: {
                                let mut fname_EVec: [::core::ffi::c_char; 500] = [0; 500];
                                let mut tmp: ::core::ffi::c_double = 0.;
                                sprintf(
                                    &raw mut fname_EVec as *mut ::core::ffi::c_char,
                                    b"%s%s_evec/evec_%d_%d\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    spin,
                                    kloop,
                                );
                                Save_EVec_CWF2W90(
                                    b"comp\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut fname_EVec as *mut ::core::ffi::c_char,
                                    &raw mut tmp,
                                    *EVec1.offset(spin as isize),
                                    Full_EVec,
                                    n,
                                    MinN,
                                    MaxN,
                                    myid2,
                                    numprocs2,
                                    is2,
                                    ie2,
                                    *MPI_CommWD2.offset(myworld2 as isize),
                                );
                                let mut fname_EVal: [::core::ffi::c_char; 500] = [0; 500];
                                sprintf(
                                    &raw mut fname_EVal as *mut ::core::ffi::c_char,
                                    b"%s%s_evec/eval_%d_%d\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                                    spin,
                                    kloop,
                                );
                                Save_EIGENVAL_CWF2W90(
                                    &raw mut fname_EVal as *mut ::core::ffi::c_char,
                                    *(*EIGEN.offset(spin as isize)).offset(kloop as isize),
                                    MinN,
                                    MaxN,
                                    myid2,
                                );
                            }
                        }
                    }
                }
                Calc_CWF_Band_Col(
                    b"calc\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (kloop0 < num_kloop0) as ::core::ffi::c_int,
                    spin,
                    kloop,
                    knum_i,
                    knum_j,
                    knum_k,
                    T_KGrids1,
                    T_KGrids2,
                    T_KGrids3,
                    sum_weights,
                    *T_k_op.offset(kloop as isize) as ::core::ffi::c_double,
                    myid0,
                    numprocs0,
                    myid1,
                    numprocs1,
                    myid2,
                    numprocs2,
                    myworld1,
                    myworld2,
                    is2,
                    ie2,
                    MP,
                    n,
                    MinN,
                    MaxN,
                    CGlobals::TNum_CWFs,
                    MPI_CommWD1,
                    Comm_World_StartID1,
                    MPI_CommWD2,
                    Comm_World_StartID2,
                    CntOLP,
                    EIGEN,
                    EVec1,
                    Full_EVec,
                    nkpath,
                    n_perk,
                    kpath,
                    kname,
                    S1,
                    order_GA,
                );
                kloop0 += 1;
            }
            if !(kloop0 < max_num_kloop0) {
                break;
            }
        }
        if !(SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
    }
    Calc_CWF_Band_Col(
        b"free\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        0 as ::core::ffi::c_int,
        spin,
        kloop,
        knum_i,
        knum_j,
        knum_k,
        T_KGrids1,
        T_KGrids2,
        T_KGrids3,
        sum_weights,
        0.0f64,
        myid0,
        numprocs0,
        myid1,
        numprocs1,
        myid2,
        numprocs2,
        myworld1,
        myworld2,
        is2,
        ie2,
        MP,
        n,
        MinN,
        MaxN,
        CGlobals::TNum_CWFs,
        MPI_CommWD1,
        Comm_World_StartID1,
        MPI_CommWD2,
        Comm_World_StartID2,
        CntOLP,
        EIGEN,
        EVec1,
        Full_EVec,
        nkpath,
        n_perk,
        kpath,
        kname,
        S1,
        order_GA,
    );
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_11845: {
            FreeArrays_Col_QAO();
        }
    }
    free(Full_EVec as *mut ::core::ffi::c_void);
    free(EVec_Rcv as *mut ::core::ffi::c_void);
    free(index_Rcv_j as *mut ::core::ffi::c_void);
    free(index_Rcv_i as *mut ::core::ffi::c_void);
    free(EVec_Snd as *mut ::core::ffi::c_void);
    free(index_Snd_j as *mut ::core::ffi::c_void);
    free(index_Snd_i as *mut ::core::ffi::c_void);
    free(Num_Rcv_EV as *mut ::core::ffi::c_void);
    free(Num_Snd_EV as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    'port_c_scope_11424: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11709: {
                free(*ReEVec0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ReEVec0 as *mut ::core::ffi::c_void);
    'port_c_scope_11426: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11676: {
                free(*ImEVec0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ImEVec0 as *mut ::core::ffi::c_void);
    'port_c_scope_11428: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11643: {
                free(*ReEVec1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ReEVec1 as *mut ::core::ffi::c_void);
    'port_c_scope_11430: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11609: {
                free(*ImEVec1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ImEVec1 as *mut ::core::ffi::c_void);
    firsttime = 0 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Calc_CWF_Band_Col(
    mut mode: *mut ::core::ffi::c_char,
    mut own_calc_flag: ::core::ffi::c_int,
    mut spin0: ::core::ffi::c_int,
    mut kloop: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut sum_weights: ::core::ffi::c_double,
    mut weight_kpoint: ::core::ffi::c_double,
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut numprocs1: ::core::ffi::c_int,
    mut myid2: ::core::ffi::c_int,
    mut numprocs2: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut myworld2: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut MinN: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut TNum_CWFs: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut MPI_CommWD2: *mut MPI_Comm,
    mut Comm_World_StartID2: *mut ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EIGEN: *mut *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut dcomplex,
    mut Full_EVec: *mut dcomplex,
    mut nkpath: ::core::ffi::c_int,
    mut n_perk: *mut ::core::ffi::c_int,
    mut kpath: *mut *mut *mut ::core::ffi::c_double,
    mut kname: *mut *mut *mut ::core::ffi::c_char,
    mut S1: *mut ::core::ffi::c_double,
    mut order_GA: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut ll1: ::core::ffi::c_int = 0;
    let mut ll2: ::core::ffi::c_int = 0;
    let mut ll3: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut mm: ::core::ffi::c_int = 0;
    let mut NumCWFs: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID2: ::core::ffi::c_int = 0;
    let mut mmin: ::core::ffi::c_int = 0;
    let mut mmax: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut current_myworld1: ::core::ffi::c_int = 0;
    let mut current_myworld2: ::core::ffi::c_int = 0;
    let mut current_kloop: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut iter: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut EVec1_size: ::core::ffi::c_int = 0;
    let mut Max_EVec1_size: ::core::ffi::c_int = 0;
    let mut sp: ::core::ffi::c_int = 0;
    let mut gidx: ::core::ffi::c_int = 0;
    let mut Lidx: ::core::ffi::c_int = 0;
    let mut dim: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut pnum: ::core::ffi::c_int = 0;
    let mut MP2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut mpi_info: [::core::ffi::c_int; 8] = [0; 8];
    let mut non_zero_sv_okay: ::core::ffi::c_int = 0;
    let mut mu: ::core::ffi::c_double = 0.;
    let mut min_mu: ::core::ffi::c_double = 0.;
    let mut max_mu: ::core::ffi::c_double = 0.;
    let mut dif: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Stime0: ::core::ffi::c_double = 0.;
    let mut Etime0: ::core::ffi::c_double = 0.;
    let mut time61: ::core::ffi::c_double = 0.0f64;
    let mut time62: ::core::ffi::c_double = 0.0f64;
    let mut time62a: ::core::ffi::c_double = 0.0f64;
    let mut time62b: ::core::ffi::c_double = 0.0f64;
    let mut time62c: ::core::ffi::c_double = 0.0f64;
    let mut time62d: ::core::ffi::c_double = 0.0f64;
    let mut time63: ::core::ffi::c_double = 0.0f64;
    let mut time64: ::core::ffi::c_double = 0.0f64;
    let mut time65: ::core::ffi::c_double = 0.0f64;
    let mut time66: ::core::ffi::c_double = 0.0f64;
    let mut time67: ::core::ffi::c_double = 0.0f64;
    let mut time68: ::core::ffi::c_double = 0.0f64;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut rtmp: ::core::ffi::c_double = 0.;
    let mut itmp: ::core::ffi::c_double = 0.;
    let mut w1: ::core::ffi::c_double = 1.0e-10f64;
    let mut sv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut rwork: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut csum_orb: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut TmpEVec1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut InProd: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut InProd_BasisFunc: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    static mut Hop: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    static mut Cs: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut Hs: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut Vs: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut Ws: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut EVs_PAO: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut WFs: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    let mut phase: dcomplex = dcomplex { r: 0., i: 0. };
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
    let mut SumHop: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TB_Hopping: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut numprocs5: ::core::ffi::c_int = 0;
    let mut myid5: ::core::ffi::c_int = 0;
    let mut mpi_comm_level5: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut fp_Hop: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_Dis_vs_H: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fDis_vs_H: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_Hop_ok: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fp_Dis_vs_H_ok: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut int_data: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    dtime(&raw mut stime);
    if strcasecmp(
        mode,
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_26087: {
            Allocate_Free_Band_Col_CWF(
                1 as ::core::ffi::c_int,
                myworld2,
                MPI_CommWD2,
                n,
                MaxN,
                TNum_CWFs,
                knum_i,
                knum_j,
                knum_k,
                &raw mut Cs,
                &raw mut Hs,
                &raw mut Vs,
                &raw mut Ws,
                &raw mut EVs_PAO,
                &raw mut WFs,
                &raw mut Hop,
            );
            return 0.0f64;
        }
    }
    if strcasecmp(mode, b"free\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_17161: {
            MPI_Allreduce(
                MPI_IN_PLACE,
                &raw mut CGlobals::DM_func as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                CGlobals::DM_func = 2.0f64 * CGlobals::DM_func / sum_weights;
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                CGlobals::DM_func = 1.0f64 * CGlobals::DM_func / sum_weights;
            }
            if myid0 == 0 as ::core::ffi::c_int {
                printf(
                    b"DM_func=%15.12f  %15.12f per (CWF*spin)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    CGlobals::DM_func,
                    CGlobals::DM_func
                        / (2 as ::core::ffi::c_int * TNum_CWFs) as ::core::ffi::c_double,
                );
            }
            'port_c_scope_17165: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_25918: {
                        MPI_Allreduce(
                            MPI_IN_PLACE,
                            (*CGlobals::CWF_Charge.offset(spin as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            TNum_CWFs,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                as MPI_Op,
                            CGlobals::mpi_comm_level1,
                        );
                        MPI_Allreduce(
                            MPI_IN_PLACE,
                            (*CGlobals::CWF_Energy.offset(spin as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            TNum_CWFs,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                as MPI_Op,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                    spin += 1;
                }
            }
            tmp = 1.0f64 / sum_weights;
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_25763: {
                    'port_c_scope_25831: {
                        i = 0 as ::core::ffi::c_int;
                        while i < TNum_CWFs {
                            'port_c_scope_25835: {
                                *(*CGlobals::CWF_Charge
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize) *= tmp;
                                *(*CGlobals::CWF_Energy
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize) *= tmp;
                                *(*CGlobals::CWF_Charge.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize) = *(*CGlobals::CWF_Charge
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize);
                                *(*CGlobals::CWF_Energy.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize) = *(*CGlobals::CWF_Energy
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize);
                            }
                            i += 1;
                        }
                    }
                }
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_25766: {
                    'port_c_scope_25767: {
                        i = 0 as ::core::ffi::c_int;
                        while i < TNum_CWFs {
                            'port_c_scope_25771: {
                                *(*CGlobals::CWF_Charge
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize) *= tmp;
                                *(*CGlobals::CWF_Charge
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(i as isize) *= tmp;
                                *(*CGlobals::CWF_Energy
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize) *= tmp;
                                *(*CGlobals::CWF_Energy
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(i as isize) *= tmp;
                            }
                            i += 1;
                        }
                    }
                }
            }
            Sum_Charges[0 as ::core::ffi::c_int as usize] = 0.0f64;
            Sum_Charges[1 as ::core::ffi::c_int as usize] = 0.0f64;
            Sum_Energies[0 as ::core::ffi::c_int as usize] = 0.0f64;
            Sum_Energies[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_17174: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_25682: {
                        'port_c_scope_25683: {
                            i = 0 as ::core::ffi::c_int;
                            while i < TNum_CWFs {
                                'port_c_scope_25687: {
                                    Sum_Charges[spin as usize] += *(*CGlobals::CWF_Charge
                                        .offset(spin as isize))
                                    .offset(i as isize);
                                    Sum_Energies[spin as usize] += *(*CGlobals::CWF_Energy
                                        .offset(spin as isize))
                                    .offset(i as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_25652: {
                    Sum_Charges[1 as ::core::ffi::c_int as usize] =
                        Sum_Charges[0 as ::core::ffi::c_int as usize];
                    Sum_Energies[1 as ::core::ffi::c_int as usize] =
                        Sum_Energies[0 as ::core::ffi::c_int as usize];
                }
            }
            if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
            {
                'port_c_scope_24165: {
                    if myid0 == Host_ID {
                        'port_c_scope_24916: {
                            let mut i0: ::core::ffi::c_int = 0;
                            let mut file_CWF_Charge: [::core::ffi::c_char; 500] = [0; 500];
                            let mut fp_CWF_Charge: *mut FILE = ::core::ptr::null_mut::<FILE>();
                            let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
                            let mut sumP: [::core::ffi::c_double; 2] = [0.; 2];
                            let mut sumE: [::core::ffi::c_double; 2] = [0.; 2];
                            let mut TZ: ::core::ffi::c_double = 0.;
                            MP2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                            TZ = 0.0f64;
                            TNum_CWFs = 0 as ::core::ffi::c_int;
                            'port_c_scope_24925: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_25574: {
                                        *MP2.offset(Gc_AN as isize) = TNum_CWFs;
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        TZ += *CGlobals::Spe_Core_Charge.offset(wan1 as isize);
                                        TNum_CWFs +=
                                            *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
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
                                'port_c_scope_24929: {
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
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"***********************************************************\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"              Populations evaluated by CWF                 \n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"***********************************************************\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"***********************************************************\n\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"  DM_func. %15.12f  %15.12f per (CWF*spin)\n\n\0"
                                            as *const u8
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
                                    'port_c_scope_24947: {
                                        Gc_AN = 1 as ::core::ffi::c_int;
                                        while Gc_AN <= CGlobals::atomnum {
                                            'port_c_scope_25290: {
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                i0 = *MP2.offset(Gc_AN as isize);
                                                sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                                sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                                'port_c_scope_25295: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= CGlobals::SpinP_switch {
                                                        'port_c_scope_25365: {
                                                            'port_c_scope_25366: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i
                                                                    < *CGlobals::CWF_Num_predefined
                                                                        .offset(wan1 as isize)
                                                                {
                                                                    'port_c_scope_25370: {
                                                                        sumP[spin as usize] +=
                                                                            *(*CGlobals::CWF_Charge.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(
                                                                                (i0 + i) as isize,
                                                                            );
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        spin += 1;
                                                    }
                                                }
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_25347: {
                                                        sumP[1 as ::core::ffi::c_int as usize] =
                                                            sumP[0 as ::core::ffi::c_int as usize];
                                                    }
                                                }
                                                fprintf(
                                                    fp_CWF_Charge,
                                                    b"   %4d %4s     %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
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
                                        b"\n\n  Orbitally decomposed populations evaluated by CWF\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    'port_c_scope_24953: {
                                        Gc_AN = 1 as ::core::ffi::c_int;
                                        while Gc_AN <= CGlobals::atomnum {
                                            'port_c_scope_24971: {
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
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
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                                sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24981: {
                                                        'port_c_scope_25090: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < *CGlobals::CWF_Num_predefined
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_25094: {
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
                                                } else if CGlobals::SpinP_switch
                                                    == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24984: {
                                                        'port_c_scope_24985: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < *CGlobals::CWF_Num_predefined
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_24989: {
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
                                    free(MP2 as *mut ::core::ffi::c_void);
                                }
                            } else {
                                'port_c_scope_24930: {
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
                'port_c_scope_24168: {
                    if myid0 == Host_ID {
                        'port_c_scope_24171: {
                            let mut i0: ::core::ffi::c_int = 0;
                            let mut file_CWF_Charge: [::core::ffi::c_char; 500] = [0; 500];
                            let mut fp_CWF_Charge: *mut FILE = ::core::ptr::null_mut::<FILE>();
                            let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
                            let mut sumP: [::core::ffi::c_double; 2] = [0.; 2];
                            let mut sumE: [::core::ffi::c_double; 2] = [0.; 2];
                            let mut TZ: ::core::ffi::c_double = 0.;
                            MP2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                            TZ = 0.0f64;
                            'port_c_scope_24179: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_24863: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        TZ += *CGlobals::Spe_Core_Charge.offset(wan1 as isize);
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            TNum_CWFs = 0 as ::core::ffi::c_int;
                            'port_c_scope_24181: {
                                gidx = 0 as ::core::ffi::c_int;
                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_24830: {
                                        *MP2.offset(gidx as isize) = TNum_CWFs;
                                        TNum_CWFs +=
                                            *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                    }
                                    gidx += 1;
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
                                'port_c_scope_24185: {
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
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"***********************************************************\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"              Populations evaluated by CWF                 \n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"***********************************************************\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"***********************************************************\n\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fprintf(
                                        fp_CWF_Charge,
                                        b"  DM_func. %15.12f  %15.12f per (CWF*spin)\n\n\0"
                                            as *const u8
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
                                    'port_c_scope_24204: {
                                        gidx = 0 as ::core::ffi::c_int;
                                        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                            'port_c_scope_24552: {
                                                i0 = *MP2.offset(gidx as isize);
                                                sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                                sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                                'port_c_scope_24556: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= CGlobals::SpinP_switch {
                                                        'port_c_scope_24622: {
                                                            'port_c_scope_24623: {
                                                                Lidx = 0 as ::core::ffi::c_int;
                                                                while Lidx
                                                                    < *CGlobals::Num_CWF_MOs_Group
                                                                        .offset(gidx as isize)
                                                                {
                                                                    'port_c_scope_24627: {
                                                                        sumP[spin as usize] +=
                                                                            *(*CGlobals::CWF_Charge.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(
                                                                                (i0 + Lidx)
                                                                                    as isize,
                                                                            );
                                                                    }
                                                                    Lidx += 1;
                                                                }
                                                            }
                                                        }
                                                        spin += 1;
                                                    }
                                                }
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24604: {
                                                        sumP[1 as ::core::ffi::c_int as usize] =
                                                            sumP[0 as ::core::ffi::c_int as usize];
                                                    }
                                                }
                                                fprintf(
                                                    fp_CWF_Charge,
                                                    b"   %4d          %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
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
                                        b"\n\n  Decomposed populations evaluated by CWF\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    'port_c_scope_24210: {
                                        gidx = 0 as ::core::ffi::c_int;
                                        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                            'port_c_scope_24228: {
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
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
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                sumP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                                sumP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24238: {
                                                        'port_c_scope_24350: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < *CGlobals::Num_CWF_MOs_Group
                                                                .offset(gidx as isize)
                                                            {
                                                                'port_c_scope_24354: {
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
                                                } else if CGlobals::SpinP_switch
                                                    == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24241: {
                                                        'port_c_scope_24242: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < *CGlobals::Num_CWF_MOs_Group
                                                                .offset(gidx as isize)
                                                            {
                                                                'port_c_scope_24246: {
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
                                    free(MP2 as *mut ::core::ffi::c_void);
                                }
                            } else {
                                'port_c_scope_24186: {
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
            MPI_Barrier(CGlobals::mpi_comm_level1);
            if CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_23902: {
                    'port_c_scope_23903: {
                        sp = 0 as ::core::ffi::c_int;
                        while sp <= CGlobals::SpinP_switch {
                            'port_c_scope_23907: {
                                'port_c_scope_23908: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::CWF_fileout_Num {
                                        'port_c_scope_23912: {
                                            if CGlobals::CWF_Guiding_Orbital
                                                == 1 as ::core::ffi::c_int
                                                || CGlobals::CWF_Guiding_Orbital
                                                    == 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_24080: {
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
                                                'port_c_scope_24083: {
                                                    gidx =
                                                        *CGlobals::CWF_file_MOs.offset(k as isize);
                                                    pnum = *CGlobals::Num_CWF_MOs_Group
                                                        .offset(gidx as isize);
                                                }
                                            }
                                            'port_c_scope_23914: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < pnum {
                                                    'port_c_scope_23918: {
                                                        'port_c_scope_23919: {
                                                            l1 = -CGlobals::CWF_Plot_SuperCells
                                                                [0 as ::core::ffi::c_int as usize];
                                                            while l1
                                                                <= CGlobals::CWF_Plot_SuperCells[0
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                            {
                                                                'port_c_scope_23923: {
                                                                    ll1 = l1
                                                                        + CGlobals::CWF_Plot_SuperCells[0
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                    'port_c_scope_23925: {
                                                                        l2 = -CGlobals::CWF_Plot_SuperCells[1
                                                                            as ::core::ffi::c_int
                                                                            as usize];
                                                                        while l2
                                                                            <= CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize]
                                                                        {
                                                                            'port_c_scope_23929: {
                                                                                ll2 = l2
                                                                                    + CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize];
                                                                                'port_c_scope_23931: {
                                                                                    l3 = -CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize];
                                                                                    while l3
                                                                                        <= CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                    {
                                                                                        'port_c_scope_23935: {
                                                                                            ll3 = l3
                                                                                                + CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize];
                                                                                            MPI_Allreduce(
                                                                                                MPI_IN_PLACE,
                                                                                                (*(*(*(*(*(*CGlobals::CWF_Coef.offset(sp as isize))
                                                                                                    .offset(k as isize))
                                                                                                    .offset(p as isize))
                                                                                                    .offset(ll1 as isize))
                                                                                                    .offset(ll2 as isize))
                                                                                                    .offset(ll3 as isize))
                                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                                n,
                                                                                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                                                                                    as MPI_Datatype,
                                                                                                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                                                                                    as MPI_Op,
                                                                                                CGlobals::mpi_comm_level1,
                                                                                            );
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
                            sp += 1;
                        }
                    }
                }
            }
            if TNum_CWFs * TNum_CWFs < numprocs0 {
                'port_c_scope_23831: {
                    numprocs5 = TNum_CWFs * TNum_CWFs;
                    Make_Comm_Worlds3(
                        CGlobals::mpi_comm_level1,
                        myid0,
                        numprocs0,
                        numprocs5,
                        &raw mut mpi_comm_level5,
                    );
                    if myid0 < numprocs5 {
                        MPI_Comm_rank(mpi_comm_level5, &raw mut myid5);
                    }
                }
            } else {
                'port_c_scope_23832: {
                    numprocs5 = numprocs0;
                    myid5 = myid0;
                    mpi_comm_level5 = CGlobals::mpi_comm_level1;
                }
            }
            if myid0 < numprocs5 {
                'port_c_scope_23393: {
                    CGlobals::np_cols_CWF5 =
                        sqrt(numprocs5 as ::core::ffi::c_float as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    while !(numprocs5 % CGlobals::np_cols_CWF5 == 0 as ::core::ffi::c_int) {
                        CGlobals::np_cols_CWF5 -= 1;
                        if !(CGlobals::np_cols_CWF5 >= 2 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    CGlobals::np_rows_CWF5 = numprocs5 / CGlobals::np_cols_CWF5;
                    nblk_m = CGlobals::NBLK;
                    while (nblk_m * CGlobals::np_rows_CWF5 > TNum_CWFs
                        || nblk_m * CGlobals::np_cols_CWF5 > TNum_CWFs)
                        && nblk_m > 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_23758: {
                            nblk_m /= 2 as ::core::ffi::c_int;
                        }
                    }
                    if nblk_m < 1 as ::core::ffi::c_int {
                        nblk_m = 1 as ::core::ffi::c_int;
                    }
                    MPI_Allreduce(
                        &raw mut nblk_m as *const ::core::ffi::c_void,
                        &raw mut CGlobals::nblk_CWF5 as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                        &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                        mpi_comm_level5,
                    );
                    CGlobals::my_prow_CWF5 = myid5 / CGlobals::np_cols_CWF5;
                    CGlobals::my_pcol_CWF5 = myid5 % CGlobals::np_cols_CWF5;
                    CGlobals::na_rows_CWF5 = numroc_(
                        &raw mut TNum_CWFs,
                        &raw mut CGlobals::nblk_CWF5,
                        &raw mut CGlobals::my_prow_CWF5,
                        &raw mut ZERO,
                        &raw mut CGlobals::np_rows_CWF5,
                    );
                    CGlobals::na_cols_CWF5 = numroc_(
                        &raw mut TNum_CWFs,
                        &raw mut CGlobals::nblk_CWF5,
                        &raw mut CGlobals::my_pcol_CWF5,
                        &raw mut ZERO,
                        &raw mut CGlobals::np_cols_CWF5,
                    );
                    CGlobals::bhandle1_CWF5 = Csys2blacs_handle(mpi_comm_level5);
                    CGlobals::ictxt1_CWF5 = CGlobals::bhandle1_CWF5;
                    Cblacs_gridinit(
                        &raw mut CGlobals::ictxt1_CWF5,
                        b"Row\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        CGlobals::np_rows_CWF5,
                        CGlobals::np_cols_CWF5,
                    );
                    MPI_Allreduce(
                        &raw mut CGlobals::na_rows_CWF5 as *const ::core::ffi::c_void,
                        &raw mut CGlobals::na_rows_max_CWF5 as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                        &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                        mpi_comm_level5,
                    );
                    MPI_Allreduce(
                        &raw mut CGlobals::na_cols_CWF5 as *const ::core::ffi::c_void,
                        &raw mut CGlobals::na_cols_max_CWF5 as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                        &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                        mpi_comm_level5,
                    );
                    descinit_(
                        &raw mut CGlobals::desc_CWF5 as *mut ::core::ffi::c_int,
                        &raw mut TNum_CWFs,
                        &raw mut TNum_CWFs,
                        &raw mut CGlobals::nblk_CWF5,
                        &raw mut CGlobals::nblk_CWF5,
                        &raw mut ZERO,
                        &raw mut ZERO,
                        &raw mut CGlobals::ictxt1_CWF5,
                        &raw mut CGlobals::na_rows_CWF5,
                        &raw mut info,
                    );
                    if CGlobals::Band_disp_switch != 0
                        && CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_23413: {
                            TB_Hopping = malloc(
                                (::core::mem::size_of::<
                                    *mut *mut *mut *mut ::core::ffi::c_double,
                                >() as size_t)
                                    .wrapping_mul(2 as size_t),
                            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_23415: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < 2 as ::core::ffi::c_int {
                                    'port_c_scope_23419: {
                                        let fresh4 = &raw mut *TB_Hopping.offset(spin as isize);
                                        *fresh4 = malloc(
                                            (::core::mem::size_of::<
                                                *mut *mut *mut ::core::ffi::c_double,
                                            >()
                                                as size_t)
                                                .wrapping_mul(knum_i as size_t),
                                        )
                                            as *mut *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_23421: {
                                            ll1 = 0 as ::core::ffi::c_int;
                                            while ll1 < knum_i {
                                                'port_c_scope_23425: {
                                                    let fresh5 = &raw mut *(*TB_Hopping
                                                        .offset(spin as isize))
                                                    .offset(ll1 as isize);
                                                    *fresh5 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(knum_j as size_t),
                                                    )
                                                        as *mut *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_23427: {
                                                        ll2 = 0 as ::core::ffi::c_int;
                                                        while ll2 < knum_j {
                                                            'port_c_scope_23431: {
                                                                let fresh6 =
                                                                    &raw mut *(*(*TB_Hopping
                                                                        .offset(spin as isize))
                                                                    .offset(ll1 as isize))
                                                                    .offset(ll2 as isize);
                                                                *fresh6 = malloc(
                                                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                                        as size_t)
                                                                        .wrapping_mul(knum_k as size_t),
                                                                ) as *mut *mut ::core::ffi::c_double;
                                                                'port_c_scope_23433: {
                                                                    ll3 = 0 as ::core::ffi::c_int;
                                                                    while ll3 < knum_k {
                                                                        'port_c_scope_23437: {
                                                                            let fresh7 = &raw mut *(*(*(*TB_Hopping
                                                                                .offset(spin as isize))
                                                                                .offset(ll1 as isize))
                                                                                .offset(ll2 as isize))
                                                                                .offset(ll3 as isize);
                                                                            *fresh7 = malloc(
                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                    .wrapping_mul(
                                                                                        (CGlobals::na_rows_CWF5 * CGlobals::na_cols_CWF5 + 1 as ::core::ffi::c_int)
                                                                                            as size_t,
                                                                                    ),
                                                                            ) as *mut ::core::ffi::c_double;
                                                                        }
                                                                        ll3 += 1;
                                                                    }
                                                                }
                                                            }
                                                            ll2 += 1;
                                                        }
                                                    }
                                                }
                                                ll1 += 1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                    }
                }
            }
            SumHop = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(TNum_CWFs as size_t)
                    .wrapping_mul(TNum_CWFs as size_t),
            ) as *mut ::core::ffi::c_double;
            if myid0 == Host_ID {
                'port_c_scope_22994: {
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
                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp_Hop.is_null() {
                        fp_Hop_ok = 1 as ::core::ffi::c_int;
                    }
                    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_23296: {
                            *int_data.offset(0 as ::core::ffi::c_int as isize) = CGlobals::atomnum;
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                        'port_c_scope_23299: {
                            *int_data.offset(0 as ::core::ffi::c_int as isize) =
                                CGlobals::Num_CWF_Grouped_Atoms;
                        }
                    }
                    *int_data.offset(1 as ::core::ffi::c_int as isize) = CGlobals::SpinP_switch;
                    *int_data.offset(2 as ::core::ffi::c_int as isize) = knum_i;
                    *int_data.offset(3 as ::core::ffi::c_int as isize) = knum_j;
                    *int_data.offset(4 as ::core::ffi::c_int as isize) = knum_k;
                    *int_data.offset(5 as ::core::ffi::c_int as isize) = TNum_CWFs;
                    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_23180: {
                            'port_c_scope_23215: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= CGlobals::atomnum {
                                    'port_c_scope_23219: {
                                        wan1 = *CGlobals::WhatSpecies.offset(i as isize);
                                        *int_data.offset((5 as ::core::ffi::c_int + i) as isize) =
                                            *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                        'port_c_scope_23183: {
                            'port_c_scope_23184: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_23188: {
                                        *int_data.offset((6 as ::core::ffi::c_int + i) as isize) =
                                            *CGlobals::Num_CWF_MOs_Group.offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    if fp_Hop_ok == 1 as ::core::ffi::c_int {
                        fwrite(
                            int_data as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (*int_data.offset(0 as ::core::ffi::c_int as isize)
                                + 6 as ::core::ffi::c_int) as size_t,
                            fp_Hop,
                        );
                    }
                    if fp_Hop_ok == 1 as ::core::ffi::c_int {
                        'port_c_scope_23008: {
                            let mut Rn: ::core::ffi::c_int = 0;
                            let mut ct_AN: ::core::ffi::c_int = 0;
                            let mut TNO1: ::core::ffi::c_int = 0;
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
                                &raw mut tvecs as *mut ::core::ffi::c_double
                                    as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                9 as size_t,
                                fp_Hop,
                            );
                        }
                    }
                }
            }
            if myid0 == 0 as ::core::ffi::c_int && CGlobals::CWF_Dis_vs_H == 1 as ::core::ffi::c_int
            {
                'port_c_scope_22919: {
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
                        fp_Dis_vs_H_ok = 1 as ::core::ffi::c_int;
                    }
                    if fp_Dis_vs_H_ok == 1 as ::core::ffi::c_int {
                        'port_c_scope_22924: {
                            fprintf(
                                fp_Dis_vs_H,
                                b"#\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_Dis_vs_H,
                                b"# spin, GA, GB, l1, l2, l3, i, j, distance (Ang.), Hopping integral (eV)\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_Dis_vs_H,
                                b"#\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
            'port_c_scope_17184: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_21486: {
                        'port_c_scope_21487: {
                            ll1 = 0 as ::core::ffi::c_int;
                            while ll1 < knum_i {
                                'port_c_scope_21491: {
                                    'port_c_scope_21492: {
                                        ll2 = 0 as ::core::ffi::c_int;
                                        while ll2 < knum_j {
                                            'port_c_scope_21496: {
                                                'port_c_scope_21497: {
                                                    ll3 = 0 as ::core::ffi::c_int;
                                                    while ll3 < knum_k {
                                                        'port_c_scope_21501: {
                                                            'port_c_scope_21502: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < TNum_CWFs * TNum_CWFs {
                                                                    'port_c_scope_22862: {
                                                                        *SumHop
                                                                            .offset(p as isize) =
                                                                            0.0f64;
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                            'port_c_scope_21503: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < CGlobals::na_rows_CWF1 {
                                                                    'port_c_scope_22708: {
                                                                        ig = CGlobals::np_rows_CWF1
                                                                            * CGlobals::nblk_CWF1
                                                                            * (i / CGlobals::nblk_CWF1)
                                                                            + i % CGlobals::nblk_CWF1
                                                                            + (CGlobals::np_rows_CWF1
                                                                                + CGlobals::my_prow_CWF1)
                                                                                % CGlobals::np_rows_CWF1
                                                                                * CGlobals::nblk_CWF1;
                                                                        if ig < TNum_CWFs {
                                                                            'port_c_scope_22712: {
                                                                                'port_c_scope_22713: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < CGlobals::na_cols_CWF1 {
                                                                                        'port_c_scope_22717: {
                                                                                            jg = CGlobals::np_cols_CWF1 * CGlobals::nblk_CWF1 * (j / CGlobals::nblk_CWF1)
                                                                                                + j % CGlobals::nblk_CWF1
                                                                                                + (CGlobals::np_cols_CWF1 + CGlobals::my_pcol_CWF1) % CGlobals::np_cols_CWF1 * CGlobals::nblk_CWF1;
                                                                                            if jg < TNum_CWFs {
                                                                                                'port_c_scope_22721: {
                                                                                                    *SumHop.offset((jg * TNum_CWFs + ig) as isize)
                                                                                                        += *(*(*(*(*Hop.offset(spin as isize)).offset(ll1 as isize))
                                                                                                            .offset(ll2 as isize))
                                                                                                            .offset(ll3 as isize))
                                                                                                            .offset((j * CGlobals::na_rows_CWF1 + i) as isize);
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
                                                            MPI_Allreduce(
                                                                MPI_IN_PLACE,
                                                                SumHop.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *mut ::core::ffi::c_void,
                                                                TNum_CWFs * TNum_CWFs,
                                                                &raw mut CGlobals::ompi_mpi_double
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Datatype,
                                                                &raw mut CGlobals::ompi_mpi_op_sum
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Op,
                                                                CGlobals::mpi_comm_level1,
                                                            );
                                                            if myid0 == Host_ID
                                                                && fp_Hop_ok
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_22645: {
                                                                    fwrite(
                                                                        SumHop as *const ::core::ffi::c_void,
                                                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                        (TNum_CWFs * TNum_CWFs) as size_t,
                                                                        fp_Hop,
                                                                    );
                                                                }
                                                            }
                                                            if myid0 == 0 as ::core::ffi::c_int
                                                                && CGlobals::CWF_Dis_vs_H
                                                                    == 1 as ::core::ffi::c_int
                                                                && fp_Dis_vs_H_ok
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_21666: {
                                                                    let mut GA: ::core::ffi::c_int =
                                                                        0;
                                                                    let mut GB: ::core::ffi::c_int =
                                                                        0;
                                                                    let mut wanA: ::core::ffi::c_int = 0;
                                                                    let mut wanB: ::core::ffi::c_int = 0;
                                                                    let mut p1: ::core::ffi::c_int =
                                                                        0;
                                                                    let mut p2: ::core::ffi::c_int =
                                                                        0;
                                                                    let mut l1: ::core::ffi::c_int =
                                                                        0;
                                                                    let mut l2: ::core::ffi::c_int =
                                                                        0;
                                                                    let mut l3: ::core::ffi::c_int =
                                                                        0;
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
                                                                    l1 = ll1 - (knum_i
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / 2 as ::core::ffi::c_int;
                                                                    l2 = ll2 - (knum_j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / 2 as ::core::ffi::c_int;
                                                                    l3 = ll3 - (knum_k
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / 2 as ::core::ffi::c_int;
                                                                    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                                                        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_21674: {
                                                                            p1 = 0 as ::core::ffi::c_int;
                                                                            'port_c_scope_22226: {
                                                                                GA = 1 as ::core::ffi::c_int;
                                                                                while GA <= CGlobals::atomnum {
                                                                                    'port_c_scope_22230: {
                                                                                        wanA = *CGlobals::WhatSpecies.offset(GA as isize);
                                                                                        p2 = 0 as ::core::ffi::c_int;
                                                                                        'port_c_scope_22233: {
                                                                                            GB = 1 as ::core::ffi::c_int;
                                                                                            while GB <= CGlobals::atomnum {
                                                                                                'port_c_scope_22247: {
                                                                                                    wanB = *CGlobals::WhatSpecies.offset(GB as isize);
                                                                                                    dx = *(*CGlobals::Gxyz.offset(GB as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                                                                        + l1 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                                        + l2 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                                        + l3 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                                        - *(*CGlobals::Gxyz.offset(GA as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize);
                                                                                                    dy = *(*CGlobals::Gxyz.offset(GB as isize))
                                                                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                                                                        + l1 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        + l2 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        + l3 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        - *(*CGlobals::Gxyz.offset(GA as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize);
                                                                                                    dz = *(*CGlobals::Gxyz.offset(GB as isize))
                                                                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                                                                        + l1 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        + l2 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        + l3 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        - *(*CGlobals::Gxyz.offset(GA as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize);
                                                                                                    dis = sqrt(dx * dx + dy * dy + dz * dz);
                                                                                                    'port_c_scope_22253: {
                                                                                                        i = 0 as ::core::ffi::c_int;
                                                                                                        while i < *CGlobals::CWF_Num_predefined.offset(wanA as isize) {
                                                                                                            'port_c_scope_22267: {
                                                                                                                'port_c_scope_22268: {
                                                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                                                    while j < *CGlobals::CWF_Num_predefined.offset(wanB as isize) {
                                                                                                                        'port_c_scope_22272: {
                                                                                                                            fprintf(
                                                                                                                                fp_Dis_vs_H,
                                                                                                                                b"%2d %2d %2d %2d %2d %2d %2d %2d  %18.15f %18.15f\n\0"
                                                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                                                spin,
                                                                                                                                GA,
                                                                                                                                GB,
                                                                                                                                l1,
                                                                                                                                l2,
                                                                                                                                l3,
                                                                                                                                i,
                                                                                                                                j,
                                                                                                                                dis * BohrR,
                                                                                                                                *SumHop.offset(((p2 + j) * TNum_CWFs + (p1 + i)) as isize)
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
                                                                                                    p2 += *CGlobals::CWF_Num_predefined.offset(wanB as isize);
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
                                                                        'port_c_scope_21677: {
                                                                            p1 = 0 as ::core::ffi::c_int;
                                                                            'port_c_scope_21679: {
                                                                                gidx1 = 0 as ::core::ffi::c_int;
                                                                                while gidx1 < CGlobals::Num_CWF_Grouped_Atoms {
                                                                                    'port_c_scope_21683: {
                                                                                        xA = 0.0f64;
                                                                                        yA = 0.0f64;
                                                                                        zA = 0.0f64;
                                                                                        'port_c_scope_21687: {
                                                                                            Lidx1 = 0 as ::core::ffi::c_int;
                                                                                            while Lidx1
                                                                                                < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx1 as isize)
                                                                                            {
                                                                                                'port_c_scope_22138: {
                                                                                                    GA = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx1 as isize))
                                                                                                        .offset(Lidx1 as isize);
                                                                                                    xA
                                                                                                        += *(*CGlobals::Gxyz.offset(GA as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize);
                                                                                                    yA
                                                                                                        += *(*CGlobals::Gxyz.offset(GA as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize);
                                                                                                    zA
                                                                                                        += *(*CGlobals::Gxyz.offset(GA as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize);
                                                                                                }
                                                                                                Lidx1 += 1;
                                                                                            }
                                                                                        }
                                                                                        xA
                                                                                            /= *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx1 as isize)
                                                                                                as ::core::ffi::c_double;
                                                                                        yA
                                                                                            /= *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx1 as isize)
                                                                                                as ::core::ffi::c_double;
                                                                                        zA
                                                                                            /= *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx1 as isize)
                                                                                                as ::core::ffi::c_double;
                                                                                        p2 = 0 as ::core::ffi::c_int;
                                                                                        'port_c_scope_21692: {
                                                                                            gidx2 = 0 as ::core::ffi::c_int;
                                                                                            while gidx2 < CGlobals::Num_CWF_Grouped_Atoms {
                                                                                                'port_c_scope_21707: {
                                                                                                    xB = 0.0f64;
                                                                                                    yB = 0.0f64;
                                                                                                    zB = 0.0f64;
                                                                                                    'port_c_scope_21711: {
                                                                                                        Lidx2 = 0 as ::core::ffi::c_int;
                                                                                                        while Lidx2
                                                                                                            < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx2 as isize)
                                                                                                        {
                                                                                                            'port_c_scope_22024: {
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
                                                                                                    xB
                                                                                                        /= *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx2 as isize)
                                                                                                            as ::core::ffi::c_double;
                                                                                                    yB
                                                                                                        /= *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx2 as isize)
                                                                                                            as ::core::ffi::c_double;
                                                                                                    zB
                                                                                                        /= *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx2 as isize)
                                                                                                            as ::core::ffi::c_double;
                                                                                                    dx = xB
                                                                                                        + l1 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                                        + l2 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                                        + l3 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                as usize][1 as ::core::ffi::c_int as usize] - xA;
                                                                                                    dy = yB
                                                                                                        + l1 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        + l2 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        + l3 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                as usize][2 as ::core::ffi::c_int as usize] - yA;
                                                                                                    dz = zB
                                                                                                        + l1 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        + l2 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        + l3 as ::core::ffi::c_double
                                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                as usize][3 as ::core::ffi::c_int as usize] - zA;
                                                                                                    dis = sqrt(dx * dx + dy * dy + dz * dz);
                                                                                                    'port_c_scope_21719: {
                                                                                                        i = 0 as ::core::ffi::c_int;
                                                                                                        while i < *CGlobals::Num_CWF_MOs_Group.offset(gidx1 as isize) {
                                                                                                            'port_c_scope_21734: {
                                                                                                                'port_c_scope_21735: {
                                                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                                                    while j < *CGlobals::Num_CWF_MOs_Group.offset(gidx2 as isize) {
                                                                                                                        'port_c_scope_21739: {
                                                                                                                            fprintf(
                                                                                                                                fp_Dis_vs_H,
                                                                                                                                b"%2d %2d %2d %2d %2d %2d %2d %2d  %18.15f %18.15f\n\0"
                                                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                                                spin,
                                                                                                                                gidx1 + 1 as ::core::ffi::c_int,
                                                                                                                                gidx2 + 1 as ::core::ffi::c_int,
                                                                                                                                l1,
                                                                                                                                l2,
                                                                                                                                l3,
                                                                                                                                i,
                                                                                                                                j,
                                                                                                                                dis * BohrR,
                                                                                                                                *SumHop.offset(((p2 + j) * TNum_CWFs + (p1 + i)) as isize)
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
                                                                                                    p2 += *CGlobals::Num_CWF_MOs_Group.offset(gidx2 as isize);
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
                                                                }
                                                            }
                                                            if CGlobals::Band_disp_switch != 0
                                                                && CGlobals::Band_Nkpath
                                                                    > 0 as ::core::ffi::c_int
                                                                && myid0 < numprocs5
                                                            {
                                                                'port_c_scope_21509: {
                                                                    'port_c_scope_21510: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i
                                                                            < CGlobals::na_rows_CWF5
                                                                        {
                                                                            'port_c_scope_21514: {
                                                                                ig = CGlobals::np_rows_CWF5 * CGlobals::nblk_CWF5 * (i / CGlobals::nblk_CWF5)
                                                                                    + i % CGlobals::nblk_CWF5
                                                                                    + (CGlobals::np_rows_CWF5 + CGlobals::my_prow_CWF5) % CGlobals::np_rows_CWF5 * CGlobals::nblk_CWF5;
                                                                                'port_c_scope_21516: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < CGlobals::na_cols_CWF5 {
                                                                                        'port_c_scope_21520: {
                                                                                            jg = CGlobals::np_cols_CWF5 * CGlobals::nblk_CWF5 * (j / CGlobals::nblk_CWF5)
                                                                                                + j % CGlobals::nblk_CWF5
                                                                                                + (CGlobals::np_cols_CWF5 + CGlobals::my_pcol_CWF5) % CGlobals::np_cols_CWF5 * CGlobals::nblk_CWF5;
                                                                                            *(*(*(*(*TB_Hopping.offset(spin as isize))
                                                                                                .offset(ll1 as isize))
                                                                                                .offset(ll2 as isize))
                                                                                                .offset(ll3 as isize))
                                                                                                .offset((j * CGlobals::na_rows_CWF5 + i) as isize) = *SumHop
                                                                                                .offset((jg * TNum_CWFs + ig) as isize);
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
                                                        ll3 += 1;
                                                    }
                                                }
                                            }
                                            ll2 += 1;
                                        }
                                    }
                                }
                                ll1 += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if myid0 == 0 as ::core::ffi::c_int
                && CGlobals::CWF_Dis_vs_H == 1 as ::core::ffi::c_int
                && fp_Dis_vs_H_ok == 1 as ::core::ffi::c_int
            {
                'port_c_scope_21460: {
                    fclose(fp_Dis_vs_H);
                }
            }
            if myid0 == Host_ID {
                'port_c_scope_21433: {
                    free(int_data as *mut ::core::ffi::c_void);
                    if fp_Hop_ok == 1 as ::core::ffi::c_int {
                        fclose(fp_Hop);
                    }
                }
            }
            if CGlobals::Band_disp_switch == 1 as ::core::ffi::c_int
                && CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int
                && myid0 < numprocs5
            {
                'port_c_scope_19516: {
                    Band_Dispersion_Col_CWF(
                        nkpath,
                        n_perk,
                        kpath,
                        kname,
                        TNum_CWFs,
                        TB_Hopping,
                        knum_i,
                        knum_j,
                        knum_k,
                        mpi_comm_level5,
                    );
                }
            }
            free(SumHop as *mut ::core::ffi::c_void);
            if myid0 < numprocs5 {
                'port_c_scope_19489: {
                    Cfree_blacs_system_handle(CGlobals::bhandle1_CWF5);
                    Cblacs_gridexit(CGlobals::ictxt1_CWF5);
                }
            }
            if CGlobals::Band_disp_switch != 0
                && CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int
                && myid0 < numprocs5
            {
                'port_c_scope_19347: {
                    'port_c_scope_19348: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < 2 as ::core::ffi::c_int {
                            'port_c_scope_19360: {
                                'port_c_scope_19361: {
                                    ll1 = 0 as ::core::ffi::c_int;
                                    while ll1 < knum_i {
                                        'port_c_scope_19376: {
                                            'port_c_scope_19377: {
                                                ll2 = 0 as ::core::ffi::c_int;
                                                while ll2 < knum_j {
                                                    'port_c_scope_19396: {
                                                        'port_c_scope_19397: {
                                                            ll3 = 0 as ::core::ffi::c_int;
                                                            while ll3 < knum_k {
                                                                'port_c_scope_19420: {
                                                                    free(
                                                                        *(*(*(*TB_Hopping.offset(spin as isize))
                                                                            .offset(ll1 as isize))
                                                                            .offset(ll2 as isize))
                                                                            .offset(ll3 as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                ll3 += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*TB_Hopping.offset(spin as isize))
                                                                .offset(ll1 as isize))
                                                            .offset(ll2 as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    ll2 += 1;
                                                }
                                            }
                                            free(
                                                *(*TB_Hopping.offset(spin as isize))
                                                    .offset(ll1 as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        ll1 += 1;
                                    }
                                }
                                free(*TB_Hopping.offset(spin as isize) as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(TB_Hopping as *mut ::core::ffi::c_void);
                }
            }
            Allocate_Free_Band_Col_CWF(
                2 as ::core::ffi::c_int,
                myworld2,
                MPI_CommWD2,
                n,
                MaxN,
                TNum_CWFs,
                knum_i,
                knum_j,
                knum_k,
                &raw mut Cs,
                &raw mut Hs,
                &raw mut Vs,
                &raw mut Ws,
                &raw mut EVs_PAO,
                &raw mut WFs,
                &raw mut Hop,
            );
            return 0.0f64;
        }
    }
    MP2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
    {
        'port_c_scope_17045: {
            TNum_CWFs = 0 as ::core::ffi::c_int;
            'port_c_scope_17088: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_17092: {
                        *MP2.offset(Gc_AN as isize) = TNum_CWFs;
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        TNum_CWFs += *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                    }
                    Gc_AN += 1;
                }
            }
        }
    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
        'port_c_scope_17048: {
            TNum_CWFs = 0 as ::core::ffi::c_int;
            'port_c_scope_17050: {
                gidx = 0 as ::core::ffi::c_int;
                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                    'port_c_scope_17054: {
                        *MP2.offset(gidx as isize) = TNum_CWFs;
                        TNum_CWFs += *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                    }
                    gidx += 1;
                }
            }
        }
    }
    EVec1_size = 0 as ::core::ffi::c_int;
    'port_c_scope_12065: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_16986: {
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
    csum_orb = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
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
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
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
        &raw mut ctmp,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    lwork = ctmp.r as ::core::ffi::c_int;
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    spin = spin0;
    'port_c_scope_12080: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows_CWF4 * CGlobals::na_cols_CWF4 {
            'port_c_scope_16715: {
                *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Hs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Ws.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Vs.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_12081: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_14793: {
                if ID == myid2 {
                    'port_c_scope_16590: {
                        if numprocs0 != 1 as ::core::ffi::c_int {
                            spin = myworld1;
                        }
                        ID2 = myid2;
                        num = n
                            * (*ie2.offset(ID2 as isize) - *is2.offset(ID2 as isize)
                                + 1 as ::core::ffi::c_int);
                        mpi_info[0 as ::core::ffi::c_int as usize] = spin;
                        mpi_info[1 as ::core::ffi::c_int as usize] = ID2;
                        mpi_info[2 as ::core::ffi::c_int as usize] = num;
                        mpi_info[3 as ::core::ffi::c_int as usize] = *is2.offset(ID2 as isize);
                        mpi_info[4 as ::core::ffi::c_int as usize] = *ie2.offset(ID2 as isize);
                        mpi_info[5 as ::core::ffi::c_int as usize] = myworld1;
                        mpi_info[6 as ::core::ffi::c_int as usize] = myworld2;
                        mpi_info[7 as ::core::ffi::c_int as usize] = kloop;
                    }
                }
                MPI_Bcast(
                    (&raw mut mpi_info as *mut ::core::ffi::c_int)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                    8 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    *MPI_CommWD2.offset(myworld2 as isize),
                );
                spin = mpi_info[0 as ::core::ffi::c_int as usize];
                ID2 = mpi_info[1 as ::core::ffi::c_int as usize];
                num = mpi_info[2 as ::core::ffi::c_int as usize];
                mmin = mpi_info[3 as ::core::ffi::c_int as usize];
                mmax = mpi_info[4 as ::core::ffi::c_int as usize];
                current_myworld1 = mpi_info[5 as ::core::ffi::c_int as usize];
                current_myworld2 = mpi_info[6 as ::core::ffi::c_int as usize];
                current_kloop = mpi_info[7 as ::core::ffi::c_int as usize];
                k1 = *T_KGrids1.offset(current_kloop as isize);
                k2 = *T_KGrids2.offset(current_kloop as isize);
                k3 = *T_KGrids3.offset(current_kloop as isize);
                'port_c_scope_14807: {
                    p = 0 as ::core::ffi::c_int;
                    while p < Max_EVec1_size {
                        'port_c_scope_16429: {
                            *InProd.offset(p as isize) =
                                Port_rcadd(0.0f64, Port_crmul(Port_c(0.0f64, 1.0f64), 0.0f64));
                            *InProd_BasisFunc.offset(p as isize) =
                                Port_rcadd(0.0f64, Port_crmul(Port_c(0.0f64, 1.0f64), 0.0f64));
                        }
                        p += 1;
                    }
                }
                if num != 0 as ::core::ffi::c_int {
                    'port_c_scope_14810: {
                        if ID == myid2 {
                            'port_c_scope_16358: {
                                'port_c_scope_16359: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < num {
                                        'port_c_scope_16363: {
                                            *TmpEVec1.offset(i as isize) = Port_rcadd(
                                                (*(*EVec1.offset(spin as isize))
                                                    .offset(i as isize))
                                                .r,
                                                Port_crmul(
                                                    Port_c(0.0f64, 1.0f64),
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .i,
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
                            *MPI_CommWD2.offset(myworld2 as isize),
                        );
                        if myworld1 == current_myworld1 && myworld2 == current_myworld2 {
                            'port_c_scope_16122: {
                                'port_c_scope_16123: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::na_cols_CWF4 {
                                        'port_c_scope_16127: {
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
                                                'port_c_scope_16131: {
                                                    'port_c_scope_16132: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::na_rows_CWF4 {
                                                            'port_c_scope_16136: {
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
                                                                    ((m1 - mmin
                                                                        + 1 as ::core::ffi::c_int)
                                                                        * n
                                                                        + ig)
                                                                        as isize,
                                                                ))
                                                                .r;
                                                                (*EVs_PAO.offset(
                                                                    (j * CGlobals::na_rows_CWF4 + i)
                                                                        as isize,
                                                                ))
                                                                .i = (*TmpEVec1.offset(
                                                                    ((m1 - mmin
                                                                        + 1 as ::core::ffi::c_int)
                                                                        * n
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
                            }
                        }
                        'port_c_scope_14816: {
                            m = 0 as ::core::ffi::c_int;
                            while m <= mmax - mmin {
                                'port_c_scope_15670: {
                                    k = 0 as ::core::ffi::c_int;
                                    'port_c_scope_15672: {
                                        AN = 1 as ::core::ffi::c_int;
                                        while AN <= CGlobals::atomnum {
                                            'port_c_scope_15676: {
                                                Gc_AN = *order_GA.offset(AN as isize);
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                'port_c_scope_15680: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_16037: {
                                                            *csum_orb.offset(i as isize) =
                                                                Port_rcadd(
                                                                    0.0f64,
                                                                    Port_crmul(
                                                                        Port_c(0.0f64, 1.0f64),
                                                                        0.0f64,
                                                                    ),
                                                                );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_15681: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_15755: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Rnh = *(*CGlobals::ncn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            wan2 = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan2 as isize);
                                                            l1 = *(*CGlobals::atv_ijk
                                                                .offset(Rnh as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                            l2 = *(*CGlobals::atv_ijk
                                                                .offset(Rnh as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                            l3 = *(*CGlobals::atv_ijk
                                                                .offset(Rnh as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                            kRn = k1 * l1 as ::core::ffi::c_double
                                                                + k2 * l2 as ::core::ffi::c_double
                                                                + k3 * l3 as ::core::ffi::c_double;
                                                            phase = Port_rcadd(
                                                                cos(2.0f64 * PI * kRn),
                                                                Port_crmul(
                                                                    Port_c(0.0f64, 1.0f64),
                                                                    sin(2.0f64 * PI * kRn),
                                                                ),
                                                            );
                                                            'port_c_scope_15765: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno1 {
                                                                    'port_c_scope_15769: {
                                                                        'port_c_scope_15770: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_15835: {
                                                                                    m1 = m * n
                                                                                        + (*MP.offset(Gh_AN as isize) - 1 as ::core::ffi::c_int
                                                                                            + j);
                                                                                    *C2.offset(j as isize) = Port_cmul(
                                                                                        phase,
                                                                                        *TmpEVec1.offset(m1 as isize),
                                                                                    );
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_15771: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_15775: {
                                                                                    *csum_orb.offset(i as isize) = Port_cadd(
                                                                                        *csum_orb.offset(i as isize),
                                                                                        Port_cmul(
                                                                                            Port_rcadd(
                                                                                                *S1.offset(k as isize),
                                                                                                Port_crmul(Port_c(0.0f64, 1.0f64), 0.0f64),
                                                                                            ),
                                                                                            *C2.offset(j as isize),
                                                                                        ),
                                                                                    );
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
                                                'port_c_scope_15682: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_15686: {
                                                            p = m * n + *MP.offset(Gc_AN as isize)
                                                                - 1 as ::core::ffi::c_int
                                                                + i;
                                                            *InProd_BasisFunc.offset(p as isize) =
                                                                Port_rcsub(
                                                                    (*csum_orb.offset(i as isize))
                                                                        .r,
                                                                    Port_crmul(
                                                                        Port_c(0.0f64, 1.0f64),
                                                                        (*csum_orb
                                                                            .offset(i as isize))
                                                                        .i,
                                                                    ),
                                                                );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            AN += 1;
                                        }
                                    }
                                }
                                m += 1;
                            }
                        }
                        if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                            || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_15075: {
                                'port_c_scope_15438: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m <= mmax - mmin {
                                        'port_c_scope_15442: {
                                            'port_c_scope_15443: {
                                                Gc_AN = 1 as ::core::ffi::c_int;
                                                while Gc_AN <= CGlobals::atomnum {
                                                    'port_c_scope_15447: {
                                                        wan1 = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(wan1 as isize);
                                                        NumCWFs = *CGlobals::CWF_Num_predefined
                                                            .offset(wan1 as isize);
                                                        'port_c_scope_15451: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < NumCWFs {
                                                                'port_c_scope_15455: {
                                                                    csum = Port_rcadd(
                                                                        0.0f64,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            0.0f64,
                                                                        ),
                                                                    );
                                                                    'port_c_scope_15457: {
                                                                        l = 0 as ::core::ffi::c_int;
                                                                        while l < tno1 {
                                                                            'port_c_scope_15488: {
                                                                                p = m * n + *MP.offset(Gc_AN as isize)
                                                                                    - 1 as ::core::ffi::c_int + l;
                                                                                csum = Port_cadd(
                                                                                    csum,
                                                                                    Port_cmul(
                                                                                        *InProd_BasisFunc.offset(p as isize),
                                                                                        Port_rcadd(
                                                                                            *(*(*CGlobals::QAO_coes.offset(spin as isize)).offset(Gc_AN as isize))
                                                                                                .offset((tno1 * i + l) as isize),
                                                                                            Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                                        ),
                                                                                    ),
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
                                                                        csum;
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    Gc_AN += 1;
                                                }
                                            }
                                        }
                                        m += 1;
                                    }
                                }
                            }
                        } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                            'port_c_scope_15078: {
                                'port_c_scope_15079: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m <= mmax - mmin {
                                        'port_c_scope_15083: {
                                            'port_c_scope_15084: {
                                                gidx = 0 as ::core::ffi::c_int;
                                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                                    'port_c_scope_15088: {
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
                                                        'port_c_scope_15091: {
                                                            Lidx = 0 as ::core::ffi::c_int;
                                                            while Lidx
                                                                < *CGlobals::CWF_Grouped_Atoms_EachNum
                                                                    .offset(gidx as isize)
                                                            {
                                                                'port_c_scope_15338: {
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
                                                        'port_c_scope_15093: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k < *CGlobals::Num_CWF_MOs_Group
                                                                .offset(gidx as isize)
                                                            {
                                                                'port_c_scope_15105: {
                                                                    csum = Port_rcadd(
                                                                        0.0f64,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            0.0f64,
                                                                        ),
                                                                    );
                                                                    'port_c_scope_15107: {
                                                                        Lidx =
                                                                            0 as ::core::ffi::c_int;
                                                                        while Lidx
                                                                            < *CGlobals::CWF_Grouped_Atoms_EachNum.offset(gidx as isize)
                                                                        {
                                                                            'port_c_scope_15139: {
                                                                                i0 = *MP3.offset(Lidx as isize);
                                                                                GA_AN = *(*CGlobals::CWF_Grouped_Atoms.offset(gidx as isize))
                                                                                    .offset(Lidx as isize);
                                                                                wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                                                tno1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                                                'port_c_scope_15144: {
                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                    while i < tno1 {
                                                                                        'port_c_scope_15148: {
                                                                                            p = m * n + *MP.offset(GA_AN as isize)
                                                                                                - 1 as ::core::ffi::c_int + i;
                                                                                            csum = Port_cadd(
                                                                                                csum,
                                                                                                Port_cmul(
                                                                                                    *InProd_BasisFunc.offset(p as isize),
                                                                                                    Port_rcadd(
                                                                                                        *(*(*CGlobals::CWF_Guiding_MOs.offset(gidx as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset((i0 + i) as isize),
                                                                                                        Port_rcmul(0.0f64, Port_c(0.0f64, 1.0f64)),
                                                                                                    ),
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
                                                                        csum;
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
                        if myworld1 == current_myworld1 && myworld2 == current_myworld2 {
                            'port_c_scope_14841: {
                                'port_c_scope_14842: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows_CWF3 {
                                        'port_c_scope_14846: {
                                            m1 = CGlobals::np_rows_CWF3
                                                * CGlobals::nblk_CWF3
                                                * (i / CGlobals::nblk_CWF3)
                                                + i % CGlobals::nblk_CWF3
                                                + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                                                    % CGlobals::np_rows_CWF3
                                                    * CGlobals::nblk_CWF3
                                                + 1 as ::core::ffi::c_int;
                                            if mmin <= m1 && m1 <= mmax {
                                                'port_c_scope_14850: {
                                                    m = m1 - mmin;
                                                    'port_c_scope_14852: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::na_cols_CWF3 {
                                                            'port_c_scope_14856: {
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
    if own_calc_flag != 0 {
        'port_c_scope_14495: {
            let mut b0: ::core::ffi::c_double = 0.;
            let mut b1: ::core::ffi::c_double = 0.;
            let mut e: ::core::ffi::c_double = 0.;
            let mut e0: ::core::ffi::c_double = 0.;
            let mut e1: ::core::ffi::c_double = 0.;
            let mut x: ::core::ffi::c_double = 0.;
            let mut weight: ::core::ffi::c_double = 0.;
            let mut in0: ::core::ffi::c_double = 0.;
            let mut in1: ::core::ffi::c_double = 0.;
            let mut out0: ::core::ffi::c_double = 0.;
            let mut out1: ::core::ffi::c_double = 0.;
            out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
            in0 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize];
            in1 = CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize];
            out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
            b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
            b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
            e0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize]
                + CGlobals::ChemP;
            e1 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize]
                + CGlobals::ChemP;
            'port_c_scope_14506: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows_CWF3 {
                    'port_c_scope_14510: {
                        m1 = CGlobals::np_rows_CWF3
                            * CGlobals::nblk_CWF3
                            * (i / CGlobals::nblk_CWF3)
                            + i % CGlobals::nblk_CWF3
                            + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                                % CGlobals::np_rows_CWF3
                                * CGlobals::nblk_CWF3
                            + 1 as ::core::ffi::c_int;
                        e = *(*(*EIGEN.offset(sp as isize)).offset(kloop as isize))
                            .offset(m1 as isize);
                        if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                            'port_c_scope_14561: {
                                weight = weight_CWF2(e, CGlobals::ChemP, in0, in1, out0, out1);
                            }
                        } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                            'port_c_scope_14564: {
                                weight = 1.0f64 / (exp(b0 * (e0 - e)) + 1.0f64)
                                    * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                                    + CGlobals::CWF_disentangling_smearing_bound;
                            }
                        }
                        'port_c_scope_14514: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols_CWF3 {
                                'port_c_scope_14518: {
                                    (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r *=
                                        weight;
                                    (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).i *=
                                        weight;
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
    if own_calc_flag != 0 && CGlobals::cwf2w90_output_flag != 0 {
        'port_c_scope_14027: {
            let mut fname_ProM: [::core::ffi::c_char; 500] = [0; 500];
            let mut fp_ProM: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut tmp: ::core::ffi::c_double = 0.;
            sprintf(
                &raw mut fname_ProM as *mut ::core::ffi::c_char,
                b"%s%s_evec/pm_%d_%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                sp,
                kloop,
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
                *MPI_CommWD2.offset(myworld2 as isize),
            );
        }
    }
    if own_calc_flag != 0 {
        'port_c_scope_13883: {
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
            'port_c_scope_13886: {
                i = 0 as ::core::ffi::c_int;
                while i < TNum_CWFs {
                    'port_c_scope_13907: {
                        dif = *sv.offset(i as isize) - 1.0f64;
                        CGlobals::DM_func +=
                            weight_kpoint * dif * dif / numprocs2 as ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
        }
    }
    if own_calc_flag != 0 {
        'port_c_scope_12323: {
            if numprocs0 == 1 as ::core::ffi::c_int {
                sp = spin;
            } else {
                sp = myworld1;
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
            Cblacs_barrier(
                CGlobals::ictxt1_CWF4,
                b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
            pzgemm_(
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
                'port_c_scope_13210: {
                    let mut idx: ::core::ffi::c_int = 0;
                    k1 = *T_KGrids1.offset(kloop as isize);
                    k2 = *T_KGrids2.offset(kloop as isize);
                    k3 = *T_KGrids3.offset(kloop as isize);
                    tmp = weight_kpoint / sum_weights;
                    'port_c_scope_13216: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::CWF_fileout_Num {
                            'port_c_scope_13220: {
                                if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                    || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13587: {
                                        Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        pnum = *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                        idx = Gc_AN;
                                    }
                                } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                                    'port_c_scope_13590: {
                                        gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                        pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                        idx = gidx;
                                    }
                                }
                                'port_c_scope_13222: {
                                    p = 0 as ::core::ffi::c_int;
                                    while p < pnum {
                                        'port_c_scope_13226: {
                                            q = *MP2.offset(idx as isize) + p;
                                            'port_c_scope_13228: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::na_cols_CWF2 {
                                                    'port_c_scope_13232: {
                                                        jg = CGlobals::np_cols_CWF2
                                                            * CGlobals::nblk_CWF2
                                                            * (j / CGlobals::nblk_CWF2)
                                                            + j % CGlobals::nblk_CWF2
                                                            + (CGlobals::np_cols_CWF2
                                                                + CGlobals::my_pcol_CWF2)
                                                                % CGlobals::np_cols_CWF2
                                                                * CGlobals::nblk_CWF2;
                                                        if q == jg {
                                                            'port_c_scope_13236: {
                                                                'port_c_scope_13237: {
                                                                    l1 = -CGlobals::CWF_Plot_SuperCells[0
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                                    while l1
                                                                        <= CGlobals::CWF_Plot_SuperCells[0
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                    {
                                                                        'port_c_scope_13241: {
                                                                            ll1 = l1
                                                                                + CGlobals::CWF_Plot_SuperCells[0 as ::core::ffi::c_int as usize];
                                                                            'port_c_scope_13243: {
                                                                                l2 = -CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize];
                                                                                while l2
                                                                                    <= CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize]
                                                                                {
                                                                                    'port_c_scope_13247: {
                                                                                        ll2 = l2
                                                                                            + CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize];
                                                                                        'port_c_scope_13249: {
                                                                                            l3 = -CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize];
                                                                                            while l3
                                                                                                <= CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                            {
                                                                                                'port_c_scope_13253: {
                                                                                                    ll3 = l3
                                                                                                        + CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize];
                                                                                                    kRn = k1 * l1 as ::core::ffi::c_double
                                                                                                        + k2 * l2 as ::core::ffi::c_double
                                                                                                        + k3 * l3 as ::core::ffi::c_double;
                                                                                                    si = sin(2.0f64 * PI * kRn);
                                                                                                    co = cos(2.0f64 * PI * kRn);
                                                                                                    'port_c_scope_13258: {
                                                                                                        i = 0 as ::core::ffi::c_int;
                                                                                                        while i < CGlobals::na_rows_CWF2 {
                                                                                                            'port_c_scope_13262: {
                                                                                                                ig = CGlobals::np_rows_CWF2 * CGlobals::nblk_CWF2 * (i / CGlobals::nblk_CWF2)
                                                                                                                    + i % CGlobals::nblk_CWF2
                                                                                                                    + (CGlobals::np_rows_CWF2 + CGlobals::my_prow_CWF2) % CGlobals::np_rows_CWF2 * CGlobals::nblk_CWF2;
                                                                                                                *(*(*(*(*(*(*CGlobals::CWF_Coef.offset(sp as isize))
                                                                                                                    .offset(k as isize))
                                                                                                                    .offset(p as isize))
                                                                                                                    .offset(ll1 as isize))
                                                                                                                    .offset(ll2 as isize))
                                                                                                                    .offset(ll3 as isize))
                                                                                                                    .offset(ig as isize)
                                                                                                                    += tmp
                                                                                                                        * ((*(*WFs.offset(sp as isize))
                                                                                                                            .offset((j * CGlobals::na_rows_CWF2 + i) as isize))
                                                                                                                            .r * co
                                                                                                                            - (*(*WFs.offset(sp as isize))
                                                                                                                                .offset((j * CGlobals::na_rows_CWF2 + i) as isize))
                                                                                                                                .i * si);
                                                                                                            }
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
                }
            }
            'port_c_scope_12337: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows_CWF3 {
                    'port_c_scope_12925: {
                        ig = CGlobals::np_rows_CWF3
                            * CGlobals::nblk_CWF3
                            * (i / CGlobals::nblk_CWF3)
                            + i % CGlobals::nblk_CWF3
                            + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                                % CGlobals::np_rows_CWF3
                                * CGlobals::nblk_CWF3
                            + 1 as ::core::ffi::c_int;
                        'port_c_scope_12927: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols_CWF3 {
                                'port_c_scope_12931: {
                                    jg = CGlobals::np_cols_CWF3
                                        * CGlobals::nblk_CWF3
                                        * (j / CGlobals::nblk_CWF3)
                                        + j % CGlobals::nblk_CWF3
                                        + (CGlobals::np_cols_CWF3 + CGlobals::my_pcol_CWF3)
                                            % CGlobals::np_cols_CWF3
                                            * CGlobals::nblk_CWF3;
                                    x = (*(*(*EIGEN.offset(sp as isize)).offset(kloop as isize))
                                        .offset(ig as isize)
                                        - CGlobals::ChemP)
                                        * CGlobals::Beta;
                                    if x <= -max_x {
                                        x = -max_x;
                                    }
                                    if max_x <= x {
                                        x = max_x;
                                    }
                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                    rtmp =
                                        (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r;
                                    itmp =
                                        (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).i;
                                    tmp = weight_kpoint * FermiF * (rtmp * rtmp + itmp * itmp);
                                    *(*CGlobals::CWF_Charge.offset(sp as isize))
                                        .offset(jg as isize) += tmp;
                                    *(*CGlobals::CWF_Energy.offset(sp as isize))
                                        .offset(jg as isize) += tmp
                                        * *(*(*EIGEN.offset(sp as isize)).offset(kloop as isize))
                                            .offset(ig as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_12338: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows_CWF3 {
                    'port_c_scope_12777: {
                        ig = CGlobals::np_rows_CWF3
                            * CGlobals::nblk_CWF3
                            * (i / CGlobals::nblk_CWF3)
                            + i % CGlobals::nblk_CWF3
                            + (CGlobals::np_rows_CWF3 + CGlobals::my_prow_CWF3)
                                % CGlobals::np_rows_CWF3
                                * CGlobals::nblk_CWF3
                            + 1 as ::core::ffi::c_int;
                        'port_c_scope_12779: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols_CWF3 {
                                'port_c_scope_12783: {
                                    x = *(*(*EIGEN.offset(sp as isize)).offset(kloop as isize))
                                        .offset(ig as isize);
                                    (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r = x
                                        * (*Hs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).r;
                                    (*Cs.offset((j * CGlobals::na_rows_CWF3 + i) as isize)).i = x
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
                b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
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
            k1 = *T_KGrids1.offset(kloop as isize);
            k2 = *T_KGrids2.offset(kloop as isize);
            k3 = *T_KGrids3.offset(kloop as isize);
            tmp = weight_kpoint / sum_weights;
            'port_c_scope_12345: {
                l1 = -(knum_i - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
                while l1 <= (knum_i - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int {
                    'port_c_scope_12368: {
                        ll1 = l1 + (knum_i - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
                        'port_c_scope_12370: {
                            l2 = -(knum_j - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
                            while l2 <= (knum_j - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_12374: {
                                    ll2 = l2
                                        + (knum_j - 1 as ::core::ffi::c_int)
                                            / 2 as ::core::ffi::c_int;
                                    'port_c_scope_12376: {
                                        l3 = -(knum_k - 1 as ::core::ffi::c_int)
                                            / 2 as ::core::ffi::c_int;
                                        while l3
                                            <= (knum_k - 1 as ::core::ffi::c_int)
                                                / 2 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12380: {
                                                ll3 = l3
                                                    + (knum_k - 1 as ::core::ffi::c_int)
                                                        / 2 as ::core::ffi::c_int;
                                                kRn = k1 * l1 as ::core::ffi::c_double
                                                    + k2 * l2 as ::core::ffi::c_double
                                                    + k3 * l3 as ::core::ffi::c_double;
                                                si = tmp * sin(-2.0f64 * PI * kRn);
                                                co = tmp * cos(-2.0f64 * PI * kRn);
                                                'port_c_scope_12385: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::na_rows_CWF1 {
                                                        'port_c_scope_12389: {
                                                            'port_c_scope_12390: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < CGlobals::na_cols_CWF1 {
                                                                    'port_c_scope_12394: {
                                                                        *(*(*(*(*Hop.offset(
                                                                            sp as isize,
                                                                        ))
                                                                        .offset(ll1 as isize))
                                                                        .offset(ll2 as isize))
                                                                        .offset(ll3 as isize))
                                                                        .offset(
                                                                            (j * CGlobals::na_rows_CWF1 + i)
                                                                                as isize,
                                                                        ) +=
                                                                            co * (*Ws.offset(
                                                                                (j * CGlobals::na_rows_CWF1
                                                                                    + i)
                                                                                    as isize,
                                                                            ))
                                                                            .r - si * (*Ws.offset(
                                                                                (j * CGlobals::na_rows_CWF1
                                                                                    + i)
                                                                                    as isize,
                                                                            ))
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
    }
    free(csum_orb as *mut ::core::ffi::c_void);
    free(TmpEVec1 as *mut ::core::ffi::c_void);
    free(MP2 as *mut ::core::ffi::c_void);
    free(InProd as *mut ::core::ffi::c_void);
    free(InProd_BasisFunc as *mut ::core::ffi::c_void);
    free(C2 as *mut ::core::ffi::c_void);
    free(sv as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
    free(rwork as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Allocate_Free_Band_Col_CWF(
    mut todo_flag: ::core::ffi::c_int,
    mut myworld2: ::core::ffi::c_int,
    mut MPI_CommWD2: *mut MPI_Comm,
    mut n: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut TNum_CWFs: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut Cs: *mut *mut dcomplex,
    mut Hs: *mut *mut dcomplex,
    mut Vs: *mut *mut dcomplex,
    mut Ws: *mut *mut dcomplex,
    mut EVs_PAO: *mut *mut dcomplex,
    mut WFs: *mut *mut *mut dcomplex,
    mut Hop: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_17552: {
            MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
            CGlobals::np_cols_CWF1 =
                sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols_CWF1 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF1 -= 1;
                if !(CGlobals::np_cols_CWF1 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF1 = numprocs2 / CGlobals::np_cols_CWF1;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF1 > MaxN
                || nblk_m * CGlobals::np_cols_CWF1 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_19246: {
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
            CGlobals::my_prow_CWF1 = myid2 / CGlobals::np_cols_CWF1;
            CGlobals::my_pcol_CWF1 = myid2 % CGlobals::np_cols_CWF1;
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
            CGlobals::bhandle1_CWF1 = Csys2blacs_handle(*MPI_CommWD2.offset(myworld2 as isize));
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
                *MPI_CommWD2.offset(myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF1 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF1 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD2.offset(myworld2 as isize),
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
                sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols_CWF2 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF2 -= 1;
                if !(CGlobals::np_cols_CWF2 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF2 = numprocs2 / CGlobals::np_cols_CWF2;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF2 > n
                || nblk_m * CGlobals::np_cols_CWF2 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_18982: {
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
            CGlobals::my_prow_CWF2 = myid2 / CGlobals::np_cols_CWF2;
            CGlobals::my_pcol_CWF2 = myid2 % CGlobals::np_cols_CWF2;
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
                *MPI_CommWD2.offset(myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD2.offset(myworld2 as isize),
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
            CGlobals::np_cols_CWF3 =
                sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols_CWF3 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF3 -= 1;
                if !(CGlobals::np_cols_CWF3 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF3 = numprocs2 / CGlobals::np_cols_CWF3;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF3 > MaxN
                || nblk_m * CGlobals::np_cols_CWF3 > TNum_CWFs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_18726: {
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
            CGlobals::my_prow_CWF3 = myid2 / CGlobals::np_cols_CWF3;
            CGlobals::my_pcol_CWF3 = myid2 % CGlobals::np_cols_CWF3;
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
                *MPI_CommWD2.offset(myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF3 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF3 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD2.offset(myworld2 as isize),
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
                sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols_CWF4 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols_CWF4 -= 1;
                if !(CGlobals::np_cols_CWF4 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows_CWF4 = numprocs2 / CGlobals::np_cols_CWF4;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows_CWF4 > n || nblk_m * CGlobals::np_cols_CWF4 > MaxN)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_18467: {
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
            CGlobals::my_prow_CWF4 = myid2 / CGlobals::np_cols_CWF4;
            CGlobals::my_pcol_CWF4 = myid2 % CGlobals::np_cols_CWF4;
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
                *MPI_CommWD2.offset(myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols_CWF4 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max_CWF4 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD2.offset(myworld2 as isize),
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
            *WFs = malloc(
                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut dcomplex;
            'port_c_scope_17624: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_18150: {
                        let fresh8 = &raw mut *(*WFs).offset(spin as isize);
                        *fresh8 =
                            malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                (CGlobals::na_rows_max_CWF2 * CGlobals::na_cols_max_CWF2
                                    + 1 as ::core::ffi::c_int)
                                    as size_t,
                            )) as *mut dcomplex;
                        'port_c_scope_18152: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows_max_CWF2 * CGlobals::na_cols_max_CWF2
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_18156: {
                                    *(*(*WFs).offset(spin as isize)).offset(i as isize) =
                                        Complex(0.0f64, 0.0f64);
                                }
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            *Cs = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                (CGlobals::na_rows_max_CWF4 * CGlobals::na_cols_max_CWF4 + 1 as ::core::ffi::c_int)
                    as size_t,
            )) as *mut dcomplex;
            *Hs = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                (CGlobals::na_rows_max_CWF4 * CGlobals::na_cols_max_CWF4 + 1 as ::core::ffi::c_int)
                    as size_t,
            )) as *mut dcomplex;
            *Vs = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                (CGlobals::na_rows_max_CWF4 * CGlobals::na_cols_max_CWF4 + 1 as ::core::ffi::c_int)
                    as size_t,
            )) as *mut dcomplex;
            *Ws = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                (CGlobals::na_rows_max_CWF4 * CGlobals::na_cols_max_CWF4 + 1 as ::core::ffi::c_int)
                    as size_t,
            )) as *mut dcomplex;
            *EVs_PAO = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                (CGlobals::na_rows_max_CWF4 * CGlobals::na_cols_max_CWF4 + 1 as ::core::ffi::c_int)
                    as size_t,
            )) as *mut dcomplex;
            *Hop = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_17631: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_17832: {
                        let fresh9 = &raw mut *(*Hop).offset(spin as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(knum_i as size_t),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_17834: {
                            i = 0 as ::core::ffi::c_int;
                            while i < knum_i {
                                'port_c_scope_17838: {
                                    let fresh10 = &raw mut *(*(*Hop).offset(spin as isize))
                                        .offset(i as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(knum_j as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_17840: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < knum_j {
                                            'port_c_scope_17844: {
                                                let fresh11 = &raw mut *(*(*(*Hop)
                                                    .offset(spin as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                *fresh11 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(knum_k as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_17846: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < knum_k {
                                                        'port_c_scope_17850: {
                                                            let fresh12 = &raw mut *(*(*(*(*Hop)
                                                                .offset(spin as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize);
                                                            *fresh12 = malloc(
                                                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                    .wrapping_mul(
                                                                        (CGlobals::na_rows_max_CWF1 * CGlobals::na_cols_max_CWF1
                                                                            + 1 as ::core::ffi::c_int) as size_t,
                                                                    ),
                                                            ) as *mut ::core::ffi::c_double;
                                                            'port_c_scope_17852: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < CGlobals::na_rows_max_CWF1
                                                                    * CGlobals::na_cols_max_CWF1
                                                                    + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_17856: {
                                                                        *(*(*(*(*(*Hop)
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(p as isize) =
                                                                            0.0f64;
                                                                    }
                                                                    p += 1;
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
                    spin += 1;
                }
            }
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_17640: {
                    PrintMemory(
                        b"Allocate_Free_Band_Col_CWF: Cs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col_CWF: Hs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col_CWF: Vs  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col_CWF: Ws  \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF3 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF3 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col_CWF: WFs \0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF2 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col_CWF: EVs_PAO\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF4 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF4 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col_CWF: Hop\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as usize,
                            )
                            .wrapping_mul(knum_i as usize)
                            .wrapping_mul(knum_j as usize)
                            .wrapping_mul(knum_k as usize)
                            .wrapping_mul(CGlobals::na_rows_max_CWF1 as usize)
                            .wrapping_mul(CGlobals::na_cols_max_CWF1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_17256: {
            free(*Cs as *mut ::core::ffi::c_void);
            free(*Hs as *mut ::core::ffi::c_void);
            free(*Vs as *mut ::core::ffi::c_void);
            free(*Ws as *mut ::core::ffi::c_void);
            'port_c_scope_17261: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_17490: {
                        free(*(*WFs).offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(*WFs as *mut ::core::ffi::c_void);
            free(*EVs_PAO as *mut ::core::ffi::c_void);
            'port_c_scope_17264: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_17336: {
                        'port_c_scope_17337: {
                            i = 0 as ::core::ffi::c_int;
                            while i < knum_i {
                                'port_c_scope_17356: {
                                    'port_c_scope_17357: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < knum_j {
                                            'port_c_scope_17380: {
                                                'port_c_scope_17381: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < knum_k {
                                                        'port_c_scope_17408: {
                                                            free(
                                                                *(*(*(*(*Hop)
                                                                    .offset(spin as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*(*Hop).offset(spin as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(*(*(*Hop).offset(spin as isize)).offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(*(*Hop).offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(*Hop as *mut ::core::ffi::c_void);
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
unsafe extern "C" fn Band_Dispersion_Col_CWF(
    mut nkpath: ::core::ffi::c_int,
    mut n_perk: *mut ::core::ffi::c_int,
    mut kpath: *mut *mut *mut ::core::ffi::c_double,
    mut kname: *mut *mut *mut ::core::ffi::c_char,
    mut TNum_CWFs: ::core::ffi::c_int,
    mut TB_Hopping: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut mpi_comm_level5: MPI_Comm,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut ll1: ::core::ffi::c_int = 0;
    let mut ll2: ::core::ffi::c_int = 0;
    let mut ll3: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinsize: ::core::ffi::c_int = 0;
    let mut i_perk: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut Hs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Cs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EigenVal: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut file_Band: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_Band: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    MPI_Comm_size(mpi_comm_level5, &raw mut numprocs);
    MPI_Comm_rank(mpi_comm_level5, &raw mut myid);
    MPI_Barrier(mpi_comm_level5);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_21370: {
            printf(
                b"Band_Dispersion_Col_CWF starts.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut TStime);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_21335: {
            spinsize = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_21338: {
            spinsize = 2 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_21341: {
            spinsize = 1 as ::core::ffi::c_int;
        }
    }
    EigenVal = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_19578: {
        ik = 0 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_21211: {
                let fresh13 = &raw mut *EigenVal.offset(ik as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*n_perk.offset(ik as isize) + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_21213: {
                    i_perk = 0 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_21217: {
                            let fresh14 =
                                &raw mut *(*EigenVal.offset(ik as isize)).offset(i_perk as isize);
                            *fresh14 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(spinsize as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_21219: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < spinsize {
                                    'port_c_scope_21223: {
                                        let fresh15 = &raw mut *(*(*EigenVal.offset(ik as isize))
                                            .offset(i_perk as isize))
                                        .offset(spin as isize);
                                        *fresh15 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (TNum_CWFs + 2 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    spin += 1;
                                }
                            }
                        }
                        i_perk += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    Hs = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
        (CGlobals::na_rows_max_CWF5 * CGlobals::na_cols_max_CWF5 + 1 as ::core::ffi::c_int)
            as size_t,
    )) as *mut dcomplex;
    Cs = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
        (CGlobals::na_rows_max_CWF5 * CGlobals::na_cols_max_CWF5 + 1 as ::core::ffi::c_int)
            as size_t,
    )) as *mut dcomplex;
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_21056: {
            printf(b"kpath\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_21058: {
                ik = 1 as ::core::ffi::c_int;
                while ik <= nkpath {
                    'port_c_scope_21062: {
                        printf(
                            b"%d (%18.15f %18.15f %18.15f)->(%18.15f %18.15f %18.15f)\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            ik,
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(ik as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                        );
                        fflush(CGlobals::stdout);
                    }
                    ik += 1;
                }
            }
        }
    }
    dtime(&raw mut SiloopTime);
    MPI_Comm_split(
        mpi_comm_level5,
        CGlobals::my_pcol_CWF5,
        CGlobals::my_prow_CWF5,
        &raw mut mpi_comm_rows,
    );
    MPI_Comm_split(
        mpi_comm_level5,
        CGlobals::my_prow_CWF5,
        CGlobals::my_pcol_CWF5,
        &raw mut mpi_comm_cols,
    );
    mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
    mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
    'port_c_scope_19587: {
        ik = 0 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_20311: {
                'port_c_scope_20312: {
                    i_perk = 0 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_20316: {
                            id = 1 as ::core::ffi::c_int;
                            k1 = *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(id as isize)
                                + (*(*(*kpath.offset(ik as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(id as isize)
                                    - *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize))
                                    * (i_perk - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    / (*n_perk.offset(ik as isize) - 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_double;
                            id = 2 as ::core::ffi::c_int;
                            k2 = *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(id as isize)
                                + (*(*(*kpath.offset(ik as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(id as isize)
                                    - *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize))
                                    * (i_perk - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    / (*n_perk.offset(ik as isize) - 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_double;
                            id = 3 as ::core::ffi::c_int;
                            k3 = *(*(*kpath.offset(ik as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(id as isize)
                                + (*(*(*kpath.offset(ik as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(id as isize)
                                    - *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize))
                                    * (i_perk - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    / (*n_perk.offset(ik as isize) - 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_double;
                            'port_c_scope_20323: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < spinsize {
                                    'port_c_scope_20327: {
                                        'port_c_scope_20328: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::na_rows_CWF5
                                                * CGlobals::na_cols_CWF5
                                            {
                                                'port_c_scope_20757: {
                                                    (*Hs.offset(i as isize)).r = 0.0f64;
                                                    (*Hs.offset(i as isize)).i = 0.0f64;
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_20329: {
                                            l1 = -(knum_i - 1 as ::core::ffi::c_int)
                                                / 2 as ::core::ffi::c_int;
                                            while l1
                                                <= (knum_i - 1 as ::core::ffi::c_int)
                                                    / 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_20472: {
                                                    ll1 = l1
                                                        + (knum_i - 1 as ::core::ffi::c_int)
                                                            / 2 as ::core::ffi::c_int;
                                                    'port_c_scope_20474: {
                                                        l2 = -(knum_j - 1 as ::core::ffi::c_int)
                                                            / 2 as ::core::ffi::c_int;
                                                        while l2
                                                            <= (knum_j - 1 as ::core::ffi::c_int)
                                                                / 2 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_20478: {
                                                                ll2 = l2
                                                                    + (knum_j
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / 2 as ::core::ffi::c_int;
                                                                'port_c_scope_20480: {
                                                                    l3 = -(knum_k
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / 2 as ::core::ffi::c_int;
                                                                    while l3 <= (knum_k
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / 2 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_20484: {
                                                                            ll3 = l3
                                                                                + (knum_k - 1 as ::core::ffi::c_int)
                                                                                    / 2 as ::core::ffi::c_int;
                                                                            kRn = k1 * l1 as ::core::ffi::c_double
                                                                                + k2 * l2 as ::core::ffi::c_double
                                                                                + k3 * l3 as ::core::ffi::c_double;
                                                                            si = sin(2.0f64
                                                                                * PI
                                                                                * kRn);
                                                                            co = cos(2.0f64
                                                                                * PI
                                                                                * kRn);
                                                                            'port_c_scope_20489: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i
                                                                                    < CGlobals::na_rows_CWF5
                                                                                {
                                                                                    'port_c_scope_20493: {
                                                                                        'port_c_scope_20494: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < CGlobals::na_cols_CWF5 {
                                                                                                'port_c_scope_20498: {
                                                                                                    (*Hs.offset((j * CGlobals::na_rows_CWF5 + i) as isize)).r
                                                                                                        += co
                                                                                                            * *(*(*(*(*TB_Hopping.offset(spin as isize))
                                                                                                                .offset(ll1 as isize))
                                                                                                                .offset(ll2 as isize))
                                                                                                                .offset(ll3 as isize))
                                                                                                                .offset((j * CGlobals::na_rows_CWF5 + i) as isize);
                                                                                                    (*Hs.offset((j * CGlobals::na_rows_CWF5 + i) as isize)).i
                                                                                                        += si
                                                                                                            * *(*(*(*(*TB_Hopping.offset(spin as isize))
                                                                                                                .offset(ll1 as isize))
                                                                                                                .offset(ll2 as isize))
                                                                                                                .offset(ll3 as isize))
                                                                                                                .offset((j * CGlobals::na_rows_CWF5 + i) as isize);
                                                                                                }
                                                                                                j += 1;
                                                                                            }
                                                                                        }
                                                                                    }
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
                                        if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                                            'port_c_scope_20332: {
                                                solve_evp_complex_(
                                                    &raw mut TNum_CWFs,
                                                    &raw mut TNum_CWFs,
                                                    Hs,
                                                    &raw mut CGlobals::na_rows_CWF5,
                                                    (*(*(*EigenVal.offset(ik as isize))
                                                        .offset(i_perk as isize))
                                                    .offset(spin as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double,
                                                    Cs,
                                                    &raw mut CGlobals::na_rows_CWF5,
                                                    &raw mut CGlobals::nblk_CWF5,
                                                    &raw mut mpi_comm_rows_int,
                                                    &raw mut mpi_comm_cols_int,
                                                );
                                            }
                                        } else if CGlobals::scf_eigen_lib_flag
                                            == 2 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_20335: {
                                                let mut mpiworld: ::core::ffi::c_int = 0;
                                                mpiworld = MPI_Comm_c2f(mpi_comm_level5);
                                                elpa_solve_evp_complex_2stage_double_impl_(
                                                    &raw mut TNum_CWFs,
                                                    &raw mut TNum_CWFs,
                                                    Hs,
                                                    &raw mut CGlobals::na_rows_CWF5,
                                                    (*(*(*EigenVal.offset(ik as isize))
                                                        .offset(i_perk as isize))
                                                    .offset(spin as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double,
                                                    Cs,
                                                    &raw mut CGlobals::na_rows_CWF5,
                                                    &raw mut CGlobals::nblk_CWF5,
                                                    &raw mut CGlobals::na_cols_CWF5,
                                                    &raw mut mpi_comm_rows_int,
                                                    &raw mut mpi_comm_cols_int,
                                                    &raw mut mpiworld,
                                                );
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                        i_perk += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    MPI_Comm_free(&raw mut mpi_comm_rows);
    MPI_Comm_free(&raw mut mpi_comm_cols);
    if myid == Host_ID {
        'port_c_scope_19715: {
            strcpy(
                &raw mut file_Band as *mut ::core::ffi::c_char,
                b".CWF.Band\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_Band as *mut ::core::ffi::c_char,
            );
            fp_Band = fopen(
                &raw mut file_Band as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_Band.is_null() {
                'port_c_scope_20237: {
                    printf(
                        b"<Band_DFT_kpath> can not open a file (%s)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut file_Band as *mut ::core::ffi::c_char,
                    );
                    return;
                }
            }
            fprintf(
                fp_Band,
                b" %d  %d  %18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                TNum_CWFs,
                CGlobals::SpinP_switch,
                CGlobals::ChemP,
            );
            'port_c_scope_19720: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_20183: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= 3 as ::core::ffi::c_int {
                            'port_c_scope_20187: {
                                fprintf(
                                    fp_Band,
                                    b"%18.15f \0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::rtv[i as usize][j as usize],
                                );
                            }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            fprintf(fp_Band, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp_Band,
                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                nkpath,
            );
            'port_c_scope_19723: {
                i = 1 as ::core::ffi::c_int;
                while i <= nkpath {
                    'port_c_scope_20049: {
                        fprintf(
                            fp_Band,
                            b"%d %18.15f %18.15f %18.15f  %18.15f %18.15f %18.15f  %s %s\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            *n_perk.offset(i as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*kname.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*kname.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_19724: {
                ik = 1 as ::core::ffi::c_int;
                while ik <= nkpath {
                    'port_c_scope_19735: {
                        'port_c_scope_19736: {
                            i_perk = 1 as ::core::ffi::c_int;
                            while i_perk <= *n_perk.offset(ik as isize) {
                                'port_c_scope_19740: {
                                    id = 1 as ::core::ffi::c_int;
                                    k1 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 2 as ::core::ffi::c_int;
                                    k2 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    id = 3 as ::core::ffi::c_int;
                                    k3 = *(*(*kpath.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*kpath.offset(ik as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*kpath.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * (i_perk - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                            / (*n_perk.offset(ik as isize)
                                                - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                    'port_c_scope_19747: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= CGlobals::SpinP_switch {
                                            'port_c_scope_19751: {
                                                fprintf(
                                                    fp_Band,
                                                    b"%d %18.15f %18.15f %18.15f\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    TNum_CWFs,
                                                    k1,
                                                    k2,
                                                    k3,
                                                );
                                                'port_c_scope_19753: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < TNum_CWFs {
                                                        'port_c_scope_19766: {
                                                            fprintf(
                                                                fp_Band,
                                                                b"%18.15f \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*(*EigenVal
                                                                    .offset(ik as isize))
                                                                .offset(i_perk as isize))
                                                                .offset(spin as isize))
                                                                .offset(l as isize),
                                                            );
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp_Band,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            spin += 1;
                                        }
                                    }
                                }
                                i_perk += 1;
                            }
                        }
                    }
                    ik += 1;
                }
            }
            fclose(fp_Band);
        }
    }
    'port_c_scope_19591: {
        ik = 0 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_19626: {
                'port_c_scope_19627: {
                    i_perk = 0 as ::core::ffi::c_int;
                    while i_perk <= *n_perk.offset(ik as isize) {
                        'port_c_scope_19643: {
                            'port_c_scope_19644: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin < spinsize {
                                    'port_c_scope_19664: {
                                        free(
                                            *(*(*EigenVal.offset(ik as isize))
                                                .offset(i_perk as isize))
                                            .offset(spin as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    spin += 1;
                                }
                            }
                            free(*(*EigenVal.offset(ik as isize)).offset(i_perk as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i_perk += 1;
                    }
                }
                free(*EigenVal.offset(ik as isize) as *mut ::core::ffi::c_void);
            }
            ik += 1;
        }
    }
    free(EigenVal as *mut ::core::ffi::c_void);
    free(Hs as *mut ::core::ffi::c_void);
    free(Cs as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
}
#[no_mangle]
pub unsafe extern "C" fn Save_EVec_CWF2W90(
    mut mode: *mut ::core::ffi::c_char,
    mut fname: *mut ::core::ffi::c_char,
    mut RealEVec: *mut ::core::ffi::c_double,
    mut CompEVec: *mut dcomplex,
    mut Full_EVec: *mut dcomplex,
    mut n: ::core::ffi::c_int,
    mut MinN: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut myid2: ::core::ffi::c_int,
    mut numprocs2: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut comm: MPI_Comm,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut is: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut NN: ::core::ffi::c_int = 0;
    let mut NS: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    NN = MaxN - MinN + 1 as ::core::ffi::c_int;
    NS = (MinN - 1 as ::core::ffi::c_int) * n;
    'port_c_scope_26714: {
        i = 0 as ::core::ffi::c_int;
        while i < n * MaxN {
            'port_c_scope_27002: {
                *Full_EVec.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    is = *is2.offset(myid2 as isize) - 1 as ::core::ffi::c_int;
    ie = *ie2.offset(myid2 as isize) - 1 as ::core::ffi::c_int;
    if strcasecmp(mode, b"comp\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_26825: {
            'port_c_scope_26914: {
                i = is;
                while i <= ie {
                    'port_c_scope_26918: {
                        'port_c_scope_26919: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_26923: {
                                    *Full_EVec.offset((i * n + j) as isize) =
                                        *CompEVec.offset(((i - is) * n + j) as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
    } else if strcasecmp(mode, b"real\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_26828: {
            'port_c_scope_26829: {
                i = is;
                while i <= ie {
                    'port_c_scope_26833: {
                        'port_c_scope_26834: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_26838: {
                                    (*Full_EVec.offset((i * n + j) as isize)).r =
                                        *RealEVec.offset(((i - is) * n + j) as isize);
                                    (*Full_EVec.offset((i * n + j) as isize)).i = 0.0f64;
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
    MPI_Allreduce(
        MPI_IN_PLACE,
        Full_EVec.offset(NS as isize) as *mut dcomplex as *mut ::core::ffi::c_void,
        2 as ::core::ffi::c_int * NN * n,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        comm,
    );
    if myid2 == 0 as ::core::ffi::c_int {
        'port_c_scope_26721: {
            fp = fopen(fname, b"wb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_26724: {
                    fwrite(
                        Full_EVec.offset(NS as isize) as *mut dcomplex
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<dcomplex>() as size_t,
                        (NN * n) as size_t,
                        fp,
                    );
                    fclose(fp);
                }
            } else {
                'port_c_scope_26725: {
                    printf(
                        b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Save_EIGENVAL_CWF2W90(
    mut fname: *mut ::core::ffi::c_char,
    mut EIGEN: *mut ::core::ffi::c_double,
    mut MinN: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut myid2: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut is: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut NN: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    NN = MaxN - MinN + 1 as ::core::ffi::c_int;
    if myid2 == 0 as ::core::ffi::c_int {
        'port_c_scope_26561: {
            fp = fopen(fname, b"wb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_26564: {
                    fwrite(
                        EIGEN.offset(MinN as isize) as *mut ::core::ffi::c_double
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<dcomplex>() as size_t,
                        NN as size_t,
                        fp,
                    );
                    fclose(fp);
                }
            } else {
                'port_c_scope_26565: {
                    printf(
                        b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fname,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Save_Projection_Matrix(
    mut mode: *mut ::core::ffi::c_char,
    mut r#fn: *mut ::core::ffi::c_char,
    mut RealA: *mut ::core::ffi::c_double,
    mut CompA: *mut dcomplex,
    mut Full_EVec: *mut dcomplex,
    mut MinN: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut TNum_CWFs: ::core::ffi::c_int,
    mut nblk_CWF3: ::core::ffi::c_int,
    mut na_rows_CWF3: ::core::ffi::c_int,
    mut na_cols_CWF3: ::core::ffi::c_int,
    mut np_rows_CWF3: ::core::ffi::c_int,
    mut np_cols_CWF3: ::core::ffi::c_int,
    mut my_prow_CWF3: ::core::ffi::c_int,
    mut my_pcol_CWF3: ::core::ffi::c_int,
    mut comm: MPI_Comm,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut NN: ::core::ffi::c_int = MaxN - MinN + 1 as ::core::ffi::c_int;
    let mut NS: ::core::ffi::c_int = (MinN - 1 as ::core::ffi::c_int) * TNum_CWFs;
    MPI_Comm_rank(comm, &raw mut myid);
    'port_c_scope_14101: {
        i = 0 as ::core::ffi::c_int;
        while i < MaxN * TNum_CWFs {
            'port_c_scope_14434: {
                *Full_EVec.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_14102: {
        i = 0 as ::core::ffi::c_int;
        while i < na_rows_CWF3 {
            'port_c_scope_14240: {
                ig = np_rows_CWF3 * nblk_CWF3 * (i / nblk_CWF3)
                    + i % nblk_CWF3
                    + (np_rows_CWF3 + my_prow_CWF3) % np_rows_CWF3 * nblk_CWF3;
                'port_c_scope_14242: {
                    j = 0 as ::core::ffi::c_int;
                    while j < na_cols_CWF3 {
                        'port_c_scope_14246: {
                            jg = np_cols_CWF3 * nblk_CWF3 * (j / nblk_CWF3)
                                + j % nblk_CWF3
                                + (np_cols_CWF3 + my_pcol_CWF3) % np_cols_CWF3 * nblk_CWF3;
                            if strcasecmp(
                                mode,
                                b"comp\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_14250: {
                                    *Full_EVec.offset((ig * TNum_CWFs + jg) as isize) =
                                        *CompA.offset((j * na_rows_CWF3 + i) as isize);
                                }
                            } else if strcasecmp(
                                mode,
                                b"real\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_14253: {
                                    (*Full_EVec.offset((ig * TNum_CWFs + jg) as isize)).r =
                                        *RealA.offset((j * na_rows_CWF3 + i) as isize);
                                    (*Full_EVec.offset((ig * TNum_CWFs + jg) as isize)).i = 0.0f64;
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
    MPI_Allreduce(
        MPI_IN_PLACE,
        Full_EVec.offset(NS as isize) as *mut dcomplex as *mut ::core::ffi::c_void,
        2 as ::core::ffi::c_int * NN * TNum_CWFs,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        comm,
    );
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_14106: {
            fp = fopen(r#fn, b"wb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_14109: {
                    fwrite(
                        Full_EVec.offset(NS as isize) as *mut dcomplex
                            as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<dcomplex>() as size_t,
                        (NN * TNum_CWFs) as size_t,
                        fp,
                    );
                    fclose(fp);
                }
            } else {
                'port_c_scope_14110: {
                    printf(
                        b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        r#fn,
                    );
                    fflush(CGlobals::stdout);
                }
            }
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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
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
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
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
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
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
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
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
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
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
        pub(super) static mut force_flag: ::core::ffi::c_int;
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
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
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
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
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
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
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
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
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
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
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
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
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
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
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
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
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
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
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
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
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
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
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
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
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
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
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
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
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
    pub(super) static mut NBLK: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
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
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut TRAN_output_hks: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_output_TranMain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_hksoutfilename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_hksfilename: [[::core::ffi::c_char; 500]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_region: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Original_Id: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Order_Lead_Side: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound_diff: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_TKspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_TKspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_integration: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Poisson_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_FFTE_CpyNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_Iter_Band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Poisson_Gpara_Scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_mixweight_H_at_boundary: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_NonSCF_bias: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_ChemP_Band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Band2NEGF_Hartree: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WhatSpecies_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_CNO_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_NO_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut natn_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ncn_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Origin_e: [[::core::ffi::c_double; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz_e: [*mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut OLP_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut H_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut DM_e: [*mut *mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut dDen_Grid_e: [*mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid_e: [*mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut IntNgrid1_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut tv_e: [[[::core::ffi::c_double; 4]; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_e: [[[::core::ffi::c_double; 4]; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodeDensity_Grid: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodeADensity_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodedVHart_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VHart_Boundary: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut dDen_IntBoundary: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut VHart_Boundary_G: [*mut dcomplex; 2];
    }
    unsafe extern "C" {
        pub(super) static mut S00_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut S01_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H00_e: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H01_e: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NUM_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut iLB_AN_e: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCC: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCL: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCR: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCL: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCR: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NUM_c: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_n_scf: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_scf: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_weight_scf: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_integ_method_scf: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_surfgreen_iteration_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_surfgreen_eps: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_num_poles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_ene: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_ene_fix: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_div: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_bias_expandenergy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_bias_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_ene: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_ene_fix: [::core::ffi::c_int; 5];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_div: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_bias_expandenergy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_bias_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_line_path_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_line_path_string: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_dos_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_dos_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_bias_apply: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_biasvoltage_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut tran_gate_voltage: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_im_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_energy_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_lower_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_upper_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_num_energy_step: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Abs: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Wgt: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut S00_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut S01_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H00_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H01_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCC_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCL_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCR_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCC_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCL_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCR_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut DM_func: ::core::ffi::c_double;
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
