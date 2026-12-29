// Original source: source/Cluster_DFT_NonCol.c.
// /**********************************************************************
//   Cluster_DFT_NonCol.c:
//
//      Cluster_DFT_NonCol.c is a subroutine to perform non-collinear
//      cluster calculations.
//
//   Log of Cluster_DFT_NonCol.c:
//
//      21/Feb./2019  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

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
    fn MPI_Reduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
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
    fn Calc_OLPmo(OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double);
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn weight_CWF2(
        e: ::core::ffi::c_double,
        ChemP: ::core::ffi::c_double,
        in0: ::core::ffi::c_double,
        in1: ::core::ffi::c_double,
        out0: ::core::ffi::c_double,
        out1: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn FermiFunc_NC(x: ::core::ffi::c_double, orb: ::core::ffi::c_int) -> ::core::ffi::c_double;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn zgetrf_(
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        ipvt: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn zgetri_(
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        ipvt: *mut ::core::ffi::c_int,
        work: *mut dcomplex,
        lwork: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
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
    fn Cblacs_barrier(_: ::core::ffi::c_int, _: *mut ::core::ffi::c_char);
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
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_NonCol(
    mut mode: *mut ::core::ffi::c_char,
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
    let mut MaxN: ::core::ffi::c_int = 0;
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
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_10881: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_30431: {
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
    'port_c_scope_10887: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_30339: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_30209: {
            MaxN = n2;
        }
    } else {
        'port_c_scope_30210: {
            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n2 as ::core::ffi::c_double * 0.20f64;
            } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n2 as ::core::ffi::c_double * 0.40f64;
            } else if strcasecmp(
                mode,
                b"lcaoout\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                lumos = n2 as ::core::ffi::c_double * 0.40f64;
            } else if strcasecmp(mode, b"xanes\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n2 as ::core::ffi::c_double * 0.40f64;
            }
            if lumos < 400.0f64 {
                lumos = 400.0f64;
            }
            MaxN = CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                + lumos as ::core::ffi::c_int;
            if n2 < MaxN {
                MaxN = n2;
            }
            if CGlobals::cal_partial_charge != 0 {
                MaxN = n2;
            }
        }
    }
    if numprocs <= MaxN {
        'port_c_scope_30061: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_30129: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_30151: {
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
        'port_c_scope_30062: {
            'port_c_scope_30063: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_30097: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_30064: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_30068: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_10890: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_30035: {
                *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_10891: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows2 {
            'port_c_scope_29922: {
                ig = CGlobals::np_rows2 * CGlobals::nblk2 * (i / CGlobals::nblk2)
                    + i % CGlobals::nblk2
                    + (CGlobals::np_rows2 + CGlobals::my_prow2) % CGlobals::np_rows2
                        * CGlobals::nblk2
                    + 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_29925: {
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
    'port_c_scope_10892: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_29803: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_29808: {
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
                    'port_c_scope_29809: {
                        *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                    }
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
    Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
    'port_c_scope_10895: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_29747: {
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
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_29511: {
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
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_29111: {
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
                'port_c_scope_29339: {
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
                'port_c_scope_29342: {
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
                'port_c_scope_29297: {
                    'port_c_scope_29298: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= n {
                            'port_c_scope_29302: {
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
            'port_c_scope_29122: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_29252: {
                        if *ko.offset(l as isize) < 1.0e-10f64 {
                            *ko.offset(l as isize) = 1.0e-10f64;
                        }
                        *ko.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                    }
                    l += 1;
                }
            }
            'port_c_scope_29123: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows {
                    'port_c_scope_29153: {
                        'port_c_scope_29154: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols {
                                'port_c_scope_29158: {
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
    'port_c_scope_10915: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows * CGlobals::na_cols {
            *iHs12.offset(i as isize) += *Cs.offset(i as isize);
            i += 1;
        }
    }
    'port_c_scope_10916: {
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
    'port_c_scope_10919: {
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
    'port_c_scope_10922: {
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
    'port_c_scope_10925: {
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
    'port_c_scope_10928: {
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
    'port_c_scope_10931: {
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
    'port_c_scope_10934: {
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
    'port_c_scope_10937: {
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
    'port_c_scope_10940: {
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
    'port_c_scope_10943: {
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
    'port_c_scope_10946: {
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
    'port_c_scope_10949: {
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
    'port_c_scope_10954: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 <= n2 {
            'port_c_scope_28028: {
                *ko.offset(i1 as isize) = 1.0e+5f64;
            }
            i1 += 1;
        }
    }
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
        'port_c_scope_27860: {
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
        'port_c_scope_27863: {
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
        'port_c_scope_27815: {
            'port_c_scope_27816: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= MaxN {
                    'port_c_scope_27820: {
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
    'port_c_scope_10966: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::na_rows2 * CGlobals::na_cols2 {
            'port_c_scope_27761: {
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
    'port_c_scope_10969: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_26953: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_26957: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows2 {
                        'port_c_scope_27429: {
                            ig = CGlobals::np_rows2 * CGlobals::nblk2 * (i / CGlobals::nblk2)
                                + i % CGlobals::nblk2
                                + (CGlobals::np_rows2 + CGlobals::my_prow2) % CGlobals::np_rows2
                                    * CGlobals::nblk2
                                + 1 as ::core::ffi::c_int;
                            if *is2.offset(IDS as isize) <= ig && ig <= *ie2.offset(IDS as isize) {
                                'port_c_scope_27433: {
                                    'port_c_scope_27434: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::na_cols2 {
                                            'port_c_scope_27438: {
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
                    'port_c_scope_27053: {
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_27388: {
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
                            'port_c_scope_27352: {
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
                            'port_c_scope_27335: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_27299: {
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
                            'port_c_scope_27262: {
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
                            'port_c_scope_27245: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                        if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_27206: {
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
                            'port_c_scope_27167: {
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
                            'port_c_scope_27147: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                    }
                } else {
                    'port_c_scope_27054: {
                        'port_c_scope_27055: {
                            k = 0 as ::core::ffi::c_int;
                            while k < *Num_Snd_EV.offset(IDS as isize) {
                                'port_c_scope_27059: {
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
                'port_c_scope_26959: {
                    k = 0 as ::core::ffi::c_int;
                    while k < *Num_Rcv_EV.offset(IDR as isize) {
                        'port_c_scope_26963: {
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
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(mode, b"ParDM\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11114: {
            let mut Beta_trial1: ::core::ffi::c_double = 0.;
            Beta_trial1 = 1.0f64 / kB / (1200.0f64 / eV2Hartree);
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 15.0f64;
            ChemP_MIN = -15.0f64;
            loop {
                'port_c_scope_26730: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    Num_State = 0.0f64;
                    'port_c_scope_26742: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= MaxN {
                            'port_c_scope_26788: {
                                x = (*ko.offset(i1 as isize) - CGlobals::ChemP) * Beta_trial1;
                                if x <= -max_x {
                                    x = -max_x;
                                }
                                if max_x <= x {
                                    x = max_x;
                                }
                                FermiF = FermiFunc_NC(x, i1);
                                Num_State = Num_State + FermiF;
                                if 0.5f64 < FermiF {
                                    CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize] = i1;
                                }
                            }
                            i1 += 1;
                        }
                    }
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-12f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 15.0f64;
            ChemP_MIN = -15.0f64;
            loop {
                'port_c_scope_26555: {
                    if loopN != 0 as ::core::ffi::c_int {
                        'port_c_scope_26702: {
                            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                        }
                    }
                    Num_State = 0.0f64;
                    'port_c_scope_26568: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= MaxN {
                            'port_c_scope_26618: {
                                x = (*ko.offset(i1 as isize) - CGlobals::ChemP) * CGlobals::Beta;
                                if x <= -max_x {
                                    x = -max_x;
                                }
                                if max_x <= x {
                                    x = max_x;
                                }
                                FermiF = FermiFunc_NC(x, i1);
                                Num_State = Num_State + FermiF;
                                if 0.5f64 < FermiF {
                                    CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize] = i1;
                                }
                            }
                            i1 += 1;
                        }
                    }
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-12f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_26543: {
                    printf(
                        b"  ChemP=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::ChemP,
                    );
                }
            }
            *Eele0.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            *Eele0.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
            'port_c_scope_19027: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= MaxN {
                    'port_c_scope_26430: {
                        x = (*ko.offset(i1 as isize) - CGlobals::ChemP) * CGlobals::Beta;
                        if x <= -max_x {
                            x = -max_x;
                        }
                        if max_x <= x {
                            x = max_x;
                        }
                        FermiF = FermiFunc_NC(x, i1);
                        *Eele0.offset(0 as ::core::ffi::c_int as isize) = *Eele0
                            .offset(0 as ::core::ffi::c_int as isize)
                            + *ko.offset(i1 as isize) * FermiF;
                    }
                    i1 += 1;
                }
            }
            if (CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize] - CGlobals::num_HOMOs
                + 1 as ::core::ffi::c_int)
                < 1 as ::core::ffi::c_int
            {
                CGlobals::num_HOMOs = CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
            }
            if CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize] + CGlobals::num_LUMOs > MaxN
            {
                CGlobals::num_LUMOs =
                    MaxN - CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
            }
            if myid == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_26363: {
                    printf(
                        b"  HOMO = %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                    );
                }
            }
            if CGlobals::MO_fileout == 1 as ::core::ffi::c_int {
                'port_c_scope_25150: {
                    let mut array0: *mut ::core::ffi::c_double =
                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                    let mut is3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    let mut ie3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    array0 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((n2 + 2 as ::core::ffi::c_int) as size_t)
                            .wrapping_mul(2 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    is3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    ie3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    if numprocs <= MaxN {
                        'port_c_scope_26173: {
                            av_num =
                                MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
                            'port_c_scope_26241: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < numprocs {
                                    'port_c_scope_26263: {
                                        *is3.offset(ID as isize) = (av_num
                                            * ID as ::core::ffi::c_double)
                                            as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int;
                                        *ie3.offset(ID as isize) = (av_num
                                            * (ID + 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double)
                                            as ::core::ffi::c_int;
                                    }
                                    ID += 1;
                                }
                            }
                            *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
                            *ie3.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
                        }
                    } else {
                        'port_c_scope_26174: {
                            'port_c_scope_26175: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < MaxN {
                                    'port_c_scope_26209: {
                                        *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                        *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    }
                                    ID += 1;
                                }
                            }
                            'port_c_scope_26176: {
                                ID = MaxN;
                                while ID < numprocs {
                                    'port_c_scope_26180: {
                                        *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                        *ie3.offset(ID as isize) = 0 as ::core::ffi::c_int;
                                    }
                                    ID += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_25157: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::num_HOMOs {
                            'port_c_scope_25682: {
                                j1 = CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize] - j;
                                (*(*(*(*(*CGlobals::HOMOs_Coef
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(j as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r = *ko.offset(j1 as isize);
                                (*(*(*(*(*CGlobals::HOMOs_Coef
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(j as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r = *ko.offset(j1 as isize);
                                if numprocs == 1 as ::core::ffi::c_int {
                                    'port_c_scope_25895: {
                                        'port_c_scope_26040: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < n2 {
                                                'port_c_scope_26044: {
                                                    m = (j1 - 1 as ::core::ffi::c_int) * n2 + k;
                                                    *array0.offset(
                                                        (2 as ::core::ffi::c_int * k) as isize,
                                                    ) = (*EVec1.offset(m as isize)).r;
                                                    *array0.offset(
                                                        (2 as ::core::ffi::c_int * k
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = (*EVec1.offset(m as isize)).i;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_25896: {
                                        po = 0 as ::core::ffi::c_int;
                                        'port_c_scope_25898: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < numprocs {
                                                if *is3.offset(ID as isize) <= j1
                                                    && j1 <= *ie3.offset(ID as isize)
                                                {
                                                    po = 1 as ::core::ffi::c_int;
                                                    ID0 = ID;
                                                    break;
                                                } else {
                                                    ID += 1;
                                                }
                                            }
                                        }
                                        if myid == ID0 {
                                            'port_c_scope_25923: {
                                                'port_c_scope_25924: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < n2 {
                                                        'port_c_scope_25928: {
                                                            m = (j1 - *is3.offset(ID0 as isize))
                                                                * n2
                                                                + k;
                                                            *array0.offset(
                                                                (2 as ::core::ffi::c_int * k)
                                                                    as isize,
                                                            ) = (*EVec1.offset(m as isize)).r;
                                                            *array0.offset(
                                                                (2 as ::core::ffi::c_int * k
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = (*EVec1.offset(m as isize)).i;
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                        }
                                        MPI_Bcast(
                                            array0 as *mut ::core::ffi::c_void,
                                            n2 * 2 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID0,
                                            CGlobals::mpi_comm_level1,
                                        );
                                    }
                                }
                                'port_c_scope_25687: {
                                    GA_AN = 1 as ::core::ffi::c_int;
                                    while GA_AN <= CGlobals::atomnum {
                                        'port_c_scope_25691: {
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            Anum = *MP.offset(GA_AN as isize);
                                            'port_c_scope_25695: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_25699: {
                                                        (*(*(*(*(*CGlobals::HOMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .r = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int) as isize,
                                                            );
                                                        (*(*(*(*(*CGlobals::HOMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .i = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                        (*(*(*(*(*CGlobals::HOMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .r = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int + n2) as isize,
                                                            );
                                                        (*(*(*(*(*CGlobals::HOMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .i = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + n2)
                                                                    as isize,
                                                            );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        GA_AN += 1;
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                    'port_c_scope_25158: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::num_LUMOs {
                            'port_c_scope_25186: {
                                j1 = CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                                    + 1 as ::core::ffi::c_int
                                    + j;
                                (*(*(*(*(*CGlobals::LUMOs_Coef
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(j as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r = *ko.offset(j1 as isize);
                                (*(*(*(*(*CGlobals::LUMOs_Coef
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(j as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r = *ko.offset(j1 as isize);
                                if numprocs == 1 as ::core::ffi::c_int {
                                    'port_c_scope_25400: {
                                        'port_c_scope_25545: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < n2 {
                                                'port_c_scope_25549: {
                                                    m = (j1 - 1 as ::core::ffi::c_int) * n2 + k;
                                                    *array0.offset(
                                                        (2 as ::core::ffi::c_int * k) as isize,
                                                    ) = (*EVec1.offset(m as isize)).r;
                                                    *array0.offset(
                                                        (2 as ::core::ffi::c_int * k
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = (*EVec1.offset(m as isize)).i;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_25401: {
                                        po = 0 as ::core::ffi::c_int;
                                        'port_c_scope_25403: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < numprocs {
                                                if *is3.offset(ID as isize) <= j1
                                                    && j1 <= *ie3.offset(ID as isize)
                                                {
                                                    po = 1 as ::core::ffi::c_int;
                                                    ID0 = ID;
                                                    break;
                                                } else {
                                                    ID += 1;
                                                }
                                            }
                                        }
                                        if myid == ID0 {
                                            'port_c_scope_25428: {
                                                'port_c_scope_25429: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < n2 {
                                                        'port_c_scope_25433: {
                                                            m = (j1 - *is3.offset(ID0 as isize))
                                                                * n2
                                                                + k;
                                                            *array0.offset(
                                                                (2 as ::core::ffi::c_int * k)
                                                                    as isize,
                                                            ) = (*EVec1.offset(m as isize)).r;
                                                            *array0.offset(
                                                                (2 as ::core::ffi::c_int * k
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = (*EVec1.offset(m as isize)).i;
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                        }
                                        MPI_Bcast(
                                            array0 as *mut ::core::ffi::c_void,
                                            n2 * 2 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID0,
                                            CGlobals::mpi_comm_level1,
                                        );
                                    }
                                }
                                'port_c_scope_25191: {
                                    GA_AN = 1 as ::core::ffi::c_int;
                                    while GA_AN <= CGlobals::atomnum {
                                        'port_c_scope_25195: {
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            Anum = *MP.offset(GA_AN as isize);
                                            'port_c_scope_25199: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_25203: {
                                                        (*(*(*(*(*CGlobals::LUMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .r = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int) as isize,
                                                            );
                                                        (*(*(*(*(*CGlobals::LUMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .i = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                        (*(*(*(*(*CGlobals::LUMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .r = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int + n2) as isize,
                                                            );
                                                        (*(*(*(*(*CGlobals::LUMOs_Coef
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(j as isize))
                                                            .offset(GA_AN as isize))
                                                            .offset(i as isize))
                                                            .i = *array0
                                                            .offset(
                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + n2)
                                                                    as isize,
                                                            );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        GA_AN += 1;
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                    free(array0 as *mut ::core::ffi::c_void);
                    free(is3 as *mut ::core::ffi::c_void);
                    free(ie3 as *mut ::core::ffi::c_void);
                }
            }
            time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                1 as ::core::ffi::c_int,
                myid,
                numprocs,
                size_H1,
                is2,
                ie2,
                MP,
                n,
                n2,
                CDM,
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                EDM,
                ko,
                DM1,
                Work1,
                EVec1,
            );
            time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                2 as ::core::ffi::c_int,
                myid,
                numprocs,
                size_H1,
                is2,
                ie2,
                MP,
                n,
                n2,
                CDM,
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                EDM,
                ko,
                DM1,
                Work1,
                EVec1,
            );
            time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                3 as ::core::ffi::c_int,
                myid,
                numprocs,
                size_H1,
                is2,
                ie2,
                MP,
                n,
                n2,
                CDM,
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                EDM,
                ko,
                DM1,
                Work1,
                EVec1,
            );
            time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                4 as ::core::ffi::c_int,
                myid,
                numprocs,
                size_H1,
                is2,
                ie2,
                MP,
                n,
                n2,
                CDM,
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                EDM,
                ko,
                DM1,
                Work1,
                EVec1,
            );
            time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                5 as ::core::ffi::c_int,
                myid,
                numprocs,
                size_H1,
                is2,
                ie2,
                MP,
                n,
                n2,
                CDM,
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                EDM,
                ko,
                DM1,
                Work1,
                EVec1,
            );
            time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                6 as ::core::ffi::c_int,
                myid,
                numprocs,
                size_H1,
                is2,
                ie2,
                MP,
                n,
                n2,
                CDM,
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                EDM,
                ko,
                DM1,
                Work1,
                EVec1,
            );
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_23024: {
                    time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                        7 as ::core::ffi::c_int,
                        myid,
                        numprocs,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        CDM,
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        EDM,
                        ko,
                        DM1,
                        Work1,
                        EVec1,
                    );
                    time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                        8 as ::core::ffi::c_int,
                        myid,
                        numprocs,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        CDM,
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        EDM,
                        ko,
                        DM1,
                        Work1,
                        EVec1,
                    );
                    time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                        9 as ::core::ffi::c_int,
                        myid,
                        numprocs,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        CDM,
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        EDM,
                        ko,
                        DM1,
                        Work1,
                        EVec1,
                    );
                    time6 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                        10 as ::core::ffi::c_int,
                        myid,
                        numprocs,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        CDM,
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        EDM,
                        ko,
                        DM1,
                        Work1,
                        EVec1,
                    );
                }
            }
            if strcasecmp(mode, b"ParDM\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_21739: {
                    'port_c_scope_21740: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 6 as ::core::ffi::c_int {
                            'port_c_scope_21744: {
                                time6 += Calc_ParDM_Cluster_non_collinear_ScaLAPACK(
                                    i, myid, numprocs, size_H1, is2, ie2, MP, n, n2, ko, DM1,
                                    Work1, EVec1,
                                );
                            }
                            i += 1;
                        }
                    }
                }
            }
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_19043: {
                MA_AN = 1 as ::core::ffi::c_int;
                while MA_AN <= CGlobals::Matomnum {
                    'port_c_scope_21073: {
                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_21077: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_21081: {
                                    wanB = *CGlobals::WhatSpecies.offset(
                                        *(*CGlobals::natn.offset(GA_AN as isize)).offset(j as isize)
                                            as isize,
                                    );
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Constraint_NCS_switch
                                            == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_21086: {
                                            'port_c_scope_21420: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_21424: {
                                                        'port_c_scope_21425: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_21429: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize]
                                                                        += *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize)
                                                                            * *(*(*(*(*nh.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                            + *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*nh.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + 2.0f64
                                                                                * *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*nh.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - 2.0f64
                                                                                * *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*nh.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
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
                                        }
                                    } else {
                                        'port_c_scope_21087: {
                                            'port_c_scope_21088: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_21092: {
                                                        'port_c_scope_21093: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_21097: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize]
                                                                        += *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize)
                                                                            * *(*(*(*(*nh.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                            - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*ImNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*nh.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*ImNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + 2.0f64
                                                                                * *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*nh.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - 2.0f64
                                                                                * *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * (*(*(*(*(*nh.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                    + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(l as isize));
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    MA_AN += 1;
                }
            }
            MPI_Allreduce(
                (&raw mut My_Eele1 as *mut ::core::ffi::c_double)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                Eele1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                (&raw mut My_Eele1 as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                Eele1.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
                'port_c_scope_20979: {
                    printf(
                        b"Eele0=%15.12f Eele1=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
            if myid == Host_ID {
                'port_c_scope_20776: {
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b"%s%s.EV\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp_EV = fopen(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp_EV.is_null() {
                        'port_c_scope_20786: {
                            setvbuf(
                                fp_EV,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                _IOFBF,
                                fp_bsize as size_t,
                            );
                            fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"      Eigenvalues (Hartree) for non-collinear KS-eq.       \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"   Chemical Potential (Hartree) = %18.14f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                            );
                            fprintf(
                                fp_EV,
                                b"   Number of States             = %18.14f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Num_State,
                            );
                            fprintf(
                                fp_EV,
                                b"   HOMO = %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp_EV,
                                b"   Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            'port_c_scope_20799: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= MaxN {
                                    'port_c_scope_20803: {
                                        fprintf(
                                            fp_EV,
                                            b"      %5d %18.14f\n\0" as *const u8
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
                    fclose(fp_EV);
                }
            }
            if 2 as ::core::ffi::c_int <= CGlobals::level_fileout {
                'port_c_scope_19071: {
                    if myid == Host_ID {
                        'port_c_scope_20716: {
                            sprintf(
                                &raw mut file_EV as *mut ::core::ffi::c_char,
                                b"%s%s.EV\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            );
                            fp_EV = fopen(
                                &raw mut file_EV as *mut ::core::ffi::c_char,
                                b"a\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut FILE;
                            if !fp_EV.is_null() {
                                'port_c_scope_20720: {
                                    setvbuf(
                                        fp_EV,
                                        &raw mut buf as *mut ::core::ffi::c_char,
                                        _IOFBF,
                                        fp_bsize as size_t,
                                    );
                                }
                            } else {
                                'port_c_scope_20721: {
                                    printf(
                                        b"Failure of saving the EV file.\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                    }
                    if myid == Host_ID {
                        'port_c_scope_20613: {
                            fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"  Eigenvalues (Hartree) and Eigenvectors for SCF KS-eq.  \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(fp_EV, b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"   Chemical Potential (Hartree) = %18.14f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                            );
                            fprintf(
                                fp_EV,
                                b"   HOMO = %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                            );
                            fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"   Real (Re) and imaginary (Im) parts of LCAO coefficients\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    let mut array0: *mut ::core::ffi::c_double =
                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                    let mut is3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    let mut ie3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    array0 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((n2 + 2 as ::core::ffi::c_int) as size_t)
                            .wrapping_mul(4 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    is3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    ie3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    if numprocs <= MaxN {
                        'port_c_scope_20424: {
                            av_num =
                                MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
                            'port_c_scope_20493: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < numprocs {
                                    'port_c_scope_20515: {
                                        *is3.offset(ID as isize) = (av_num
                                            * ID as ::core::ffi::c_double)
                                            as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int;
                                        *ie3.offset(ID as isize) = (av_num
                                            * (ID + 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double)
                                            as ::core::ffi::c_int;
                                    }
                                    ID += 1;
                                }
                            }
                            *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
                            *ie3.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
                        }
                    } else {
                        'port_c_scope_20425: {
                            'port_c_scope_20426: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < MaxN {
                                    'port_c_scope_20461: {
                                        *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                        *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    }
                                    ID += 1;
                                }
                            }
                            'port_c_scope_20427: {
                                ID = MaxN;
                                while ID < numprocs {
                                    'port_c_scope_20431: {
                                        *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                        *ie3.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                    }
                                    ID += 1;
                                }
                            }
                        }
                    }
                    num0 = 2 as ::core::ffi::c_int;
                    num1 = MaxN / num0
                        + 1 as ::core::ffi::c_int
                            * (MaxN % num0 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                    'port_c_scope_19082: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= num1 {
                            'port_c_scope_19123: {
                                if myid == Host_ID {
                                    'port_c_scope_20197: {
                                        fprintf(
                                            fp_EV,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        'port_c_scope_20199: {
                                            i1 = -(2 as ::core::ffi::c_int);
                                            while i1 <= 0 as ::core::ffi::c_int {
                                                'port_c_scope_20203: {
                                                    fprintf(
                                                        fp_EV,
                                                        b"                     \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    'port_c_scope_20205: {
                                                        j = 1 as ::core::ffi::c_int;
                                                        while j <= num0 {
                                                            'port_c_scope_20244: {
                                                                j1 = num0
                                                                    * (i - 1 as ::core::ffi::c_int)
                                                                    + j;
                                                                if j1 <= MaxN {
                                                                    'port_c_scope_20248: {
                                                                        if i1 == -(2
                                                                            as ::core::ffi::c_int)
                                                                        {
                                                                            'port_c_scope_20251: {
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b" %4d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    j1,
                                                                                );
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b"                                   \0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                );
                                                                            }
                                                                        } else if i1 == -(1
                                                                            as ::core::ffi::c_int)
                                                                        {
                                                                            'port_c_scope_20254: {
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b"   %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    *ko.offset(j1 as isize),
                                                                                );
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b"                             \0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                );
                                                                            }
                                                                        } else if i1 == 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_20257: {
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b"     Re(U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b"     Im(U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b"     Re(D)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                                fprintf(
                                                                                    fp_EV,
                                                                                    b"     Im(D)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    fprintf(
                                                        fp_EV,
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    if i1 == -(1 as ::core::ffi::c_int) {
                                                        fprintf(
                                                            fp_EV,
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                    if i1 == 0 as ::core::ffi::c_int {
                                                        fprintf(
                                                            fp_EV,
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                    }
                                }
                                if numprocs == 1 as ::core::ffi::c_int {
                                    'port_c_scope_19858: {
                                        'port_c_scope_20076: {
                                            j = 1 as ::core::ffi::c_int;
                                            while j <= num0 {
                                                'port_c_scope_20080: {
                                                    j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                    if j1 <= MaxN {
                                                        'port_c_scope_20084: {
                                                            'port_c_scope_20085: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < n2 {
                                                                    'port_c_scope_20089: {
                                                                        m = (j1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            * n2
                                                                            + k;
                                                                        *array0
                                                                            .offset(
                                                                                ((j - 1 as ::core::ffi::c_int) * n2
                                                                                    * 2 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * k)
                                                                                    as isize,
                                                                            ) = (*EVec1.offset(m as isize)).r;
                                                                        *array0
                                                                            .offset(
                                                                                ((j - 1 as ::core::ffi::c_int) * n2
                                                                                    * 2 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * k
                                                                                    + 1 as ::core::ffi::c_int) as isize,
                                                                            ) = (*EVec1.offset(m as isize)).i;
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_19859: {
                                        'port_c_scope_19860: {
                                            j = 1 as ::core::ffi::c_int;
                                            while j <= num0 {
                                                'port_c_scope_19864: {
                                                    j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                    po = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_19867: {
                                                        ID = 0 as ::core::ffi::c_int;
                                                        while ID < numprocs {
                                                            if *is3.offset(ID as isize) <= j1
                                                                && j1 <= *ie3.offset(ID as isize)
                                                            {
                                                                po = 1 as ::core::ffi::c_int;
                                                                ID0 = ID;
                                                                break;
                                                            } else {
                                                                ID += 1;
                                                            }
                                                        }
                                                    }
                                                    if j1 <= MaxN {
                                                        'port_c_scope_19870: {
                                                            if myid == ID0 {
                                                                'port_c_scope_19908: {
                                                                    'port_c_scope_19909: {
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        while k < n2 {
                                                                            'port_c_scope_19913: {
                                                                                m = (j1 - *is3
                                                                                    .offset(
                                                                                    ID0 as isize,
                                                                                )) * n2
                                                                                    + k;
                                                                                *array0
                                                                                    .offset(
                                                                                        ((j - 1 as ::core::ffi::c_int) * n2
                                                                                            * 2 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * k)
                                                                                            as isize,
                                                                                    ) = (*EVec1.offset(m as isize)).r;
                                                                                *array0
                                                                                    .offset(
                                                                                        ((j - 1 as ::core::ffi::c_int) * n2
                                                                                            * 2 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * k
                                                                                            + 1 as ::core::ffi::c_int) as isize,
                                                                                    ) = (*EVec1.offset(m as isize)).i;
                                                                            }
                                                                            k += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            MPI_Bcast(
                                                                array0.offset(
                                                                    ((j - 1 as ::core::ffi::c_int)
                                                                        * n2
                                                                        * 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *mut ::core::ffi::c_void,
                                                                n2 * 2 as ::core::ffi::c_int,
                                                                &raw mut CGlobals::ompi_mpi_double
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Datatype,
                                                                ID0,
                                                                CGlobals::mpi_comm_level1,
                                                            );
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                }
                                Name_Angular[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    b"s          \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[1 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    b"px         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] =
                                    b"py         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize] =
                                    b"pz         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[2 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    b"d3z^2-r^2  \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] =
                                    b"dx^2-y^2   \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize] =
                                    b"dxy        \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize] =
                                    b"dxz        \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[2 as ::core::ffi::c_int as usize]
                                    [4 as ::core::ffi::c_int as usize] =
                                    b"dyz        \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[3 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    b"f5z^2-3r^2 \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] =
                                    b"f5xz^2-xr^2\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize] =
                                    b"f5yz^2-yr^2\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize] =
                                    b"fzx^2-zy^2 \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[3 as ::core::ffi::c_int as usize]
                                    [4 as ::core::ffi::c_int as usize] =
                                    b"fxyz       \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[3 as ::core::ffi::c_int as usize]
                                    [5 as ::core::ffi::c_int as usize] =
                                    b"fx^3-3*xy^2\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[3 as ::core::ffi::c_int as usize]
                                    [6 as ::core::ffi::c_int as usize] =
                                    b"f3yx^2-y^3 \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    b"g1         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] =
                                    b"g2         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize] =
                                    b"g3         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize] =
                                    b"g4         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [4 as ::core::ffi::c_int as usize] =
                                    b"g5         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [5 as ::core::ffi::c_int as usize] =
                                    b"g6         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [6 as ::core::ffi::c_int as usize] =
                                    b"g7         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [7 as ::core::ffi::c_int as usize] =
                                    b"g8         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Angular[4 as ::core::ffi::c_int as usize]
                                    [8 as ::core::ffi::c_int as usize] =
                                    b"g9         \0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Multiple[0 as ::core::ffi::c_int as usize] =
                                    b"0\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Multiple[1 as ::core::ffi::c_int as usize] =
                                    b"1\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Multiple[2 as ::core::ffi::c_int as usize] =
                                    b"2\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Multiple[3 as ::core::ffi::c_int as usize] =
                                    b"3\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Multiple[4 as ::core::ffi::c_int as usize] =
                                    b"4\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                Name_Multiple[5 as ::core::ffi::c_int as usize] =
                                    b"5\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char;
                                if myid == Host_ID {
                                    'port_c_scope_19159: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        'port_c_scope_19161: {
                                            Gc_AN = 1 as ::core::ffi::c_int;
                                            while Gc_AN <= CGlobals::atomnum {
                                                'port_c_scope_19165: {
                                                    wan1 = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    'port_c_scope_19167: {
                                                        l = 0 as ::core::ffi::c_int;
                                                        while l <= Supported_MaxL {
                                                            'port_c_scope_19171: {
                                                                'port_c_scope_19172: {
                                                                    mul = 0 as ::core::ffi::c_int;
                                                                    while mul
                                                                        < *(*CGlobals::Spe_Num_CBasis
                                                                            .offset(wan1 as isize))
                                                                        .offset(l as isize)
                                                                    {
                                                                        'port_c_scope_19176: {
                                                                            'port_c_scope_19177: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m
                                                                                    < 2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_19181: {
                                                                                        if l == 0 as ::core::ffi::c_int
                                                                                            && mul == 0 as ::core::ffi::c_int
                                                                                            && m == 0 as ::core::ffi::c_int
                                                                                        {
                                                                                            fprintf(
                                                                                                fp_EV,
                                                                                                b"%4d %3s %s %s\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                                Gc_AN,
                                                                                                *CGlobals::SpeName.offset(wan1 as isize),
                                                                                                Name_Multiple[mul as usize],
                                                                                                Name_Angular[l as usize][m as usize],
                                                                                            );
                                                                                        } else {
                                                                                            fprintf(
                                                                                                fp_EV,
                                                                                                b"         %s %s\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                                Name_Multiple[mul as usize],
                                                                                                Name_Angular[l as usize][m as usize],
                                                                                            );
                                                                                        }
                                                                                        'port_c_scope_19183: {
                                                                                            j = 1 as ::core::ffi::c_int;
                                                                                            while j <= num0 {
                                                                                                'port_c_scope_19226: {
                                                                                                    j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                                                                    if (0 as ::core::ffi::c_int) < i1 && j1 <= MaxN {
                                                                                                        'port_c_scope_19230: {
                                                                                                            fprintf(
                                                                                                                fp_EV,
                                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                *array0
                                                                                                                    .offset(
                                                                                                                        ((j - 1 as ::core::ffi::c_int) * n2
                                                                                                                            * 2 as ::core::ffi::c_int
                                                                                                                            + 2 as ::core::ffi::c_int * (i1 - 1 as ::core::ffi::c_int))
                                                                                                                            as isize,
                                                                                                                    ),
                                                                                                            );
                                                                                                            fprintf(
                                                                                                                fp_EV,
                                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                *array0
                                                                                                                    .offset(
                                                                                                                        ((j - 1 as ::core::ffi::c_int) * n2
                                                                                                                            * 2 as ::core::ffi::c_int
                                                                                                                            + 2 as ::core::ffi::c_int * (i1 - 1 as ::core::ffi::c_int)
                                                                                                                            + 1 as ::core::ffi::c_int) as isize,
                                                                                                                    ),
                                                                                                            );
                                                                                                            fprintf(
                                                                                                                fp_EV,
                                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                *array0
                                                                                                                    .offset(
                                                                                                                        ((j - 1 as ::core::ffi::c_int) * n2
                                                                                                                            * 2 as ::core::ffi::c_int
                                                                                                                            + 2 as ::core::ffi::c_int * (i1 - 1 as ::core::ffi::c_int)
                                                                                                                            + n2) as isize,
                                                                                                                    ),
                                                                                                            );
                                                                                                            fprintf(
                                                                                                                fp_EV,
                                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                *array0
                                                                                                                    .offset(
                                                                                                                        ((j - 1 as ::core::ffi::c_int) * n2
                                                                                                                            * 2 as ::core::ffi::c_int
                                                                                                                            + 2 as ::core::ffi::c_int * (i1 - 1 as ::core::ffi::c_int)
                                                                                                                            + 1 as ::core::ffi::c_int + n2) as isize,
                                                                                                                    ),
                                                                                                            );
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                j += 1;
                                                                                            }
                                                                                        }
                                                                                        fprintf(
                                                                                            fp_EV,
                                                                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        );
                                                                                        if i1 == -(1 as ::core::ffi::c_int) {
                                                                                            fprintf(
                                                                                                fp_EV,
                                                                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                            );
                                                                                        }
                                                                                        if i1 == 0 as ::core::ffi::c_int {
                                                                                            fprintf(
                                                                                                fp_EV,
                                                                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                            );
                                                                                        }
                                                                                        i1 += 1;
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
                                                Gc_AN += 1;
                                            }
                                        }
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    free(array0 as *mut ::core::ffi::c_void);
                    free(is3 as *mut ::core::ffi::c_void);
                    free(ie3 as *mut ::core::ffi::c_void);
                    if myid == Host_ID {
                        'port_c_scope_19088: {
                            fclose(fp_EV);
                        }
                    }
                }
            }
        }
    } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11117: {
            Save_DOS_NonCol(n, n2, MaxN, MP, CntOLP, EVec1, ko);
        }
    } else if strcasecmp(
        mode,
        b"lcaoout\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11120: {
            Save_LCAO_NonCol(n, n2, MaxN, MP, CntOLP, EVec1, ko);
        }
    } else if strcasecmp(mode, b"xanes\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11123: {
            Calc_XANES_NonCol(n, n2, MaxN, MP, is2, ie2, EVec1, ko);
        }
    }
    free(Num_Snd_EV as *mut ::core::ffi::c_void);
    free(Num_Rcv_EV as *mut ::core::ffi::c_void);
    free(index_Snd_i as *mut ::core::ffi::c_void);
    free(index_Snd_j as *mut ::core::ffi::c_void);
    free(EVec_Snd as *mut ::core::ffi::c_void);
    free(index_Rcv_i as *mut ::core::ffi::c_void);
    free(index_Rcv_j as *mut ::core::ffi::c_void);
    free(EVec_Rcv as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
#[no_mangle]
pub unsafe extern "C" fn Calc_DM_Cluster_non_collinear_ScaLAPACK(
    mut calc_flag: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut iDM0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut DM1: *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut EVec1: *mut dcomplex,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut FermiF2: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut diffF: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    dtime(&raw mut stime);
    'port_c_scope_23098: {
        i = 0 as ::core::ffi::c_int;
        while i < size_H1 {
            'port_c_scope_24760: {
                *DM1.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_23099: {
        k = *is2.offset(myid as isize);
        while k <= *ie2.offset(myid as isize) {
            'port_c_scope_23758: {
                x = (*ko.offset(k as isize) - CGlobals::ChemP) * CGlobals::Beta;
                if x <= -max_x {
                    x = -max_x;
                }
                if max_x <= x {
                    x = max_x;
                }
                FermiF = FermiFunc_NC(x, k);
                if 11 as ::core::ffi::c_int <= calc_flag && CGlobals::cal_partial_charge != 0 {
                    'port_c_scope_24613: {
                        x2 = (*ko.offset(k as isize)
                            - (CGlobals::ChemP + CGlobals::ene_win_partial_charge))
                            * CGlobals::Beta;
                        if x2 <= -max_x {
                            x2 = -max_x;
                        }
                        if max_x <= x2 {
                            x2 = max_x;
                        }
                        FermiF2 = FermiFunc_NC(x2, k);
                        diffF = fabs(FermiF - FermiF2);
                    }
                }
                if FermiEps < FermiF {
                    'port_c_scope_23766: {
                        p = 0 as ::core::ffi::c_int;
                        'port_c_scope_23768: {
                            GA_AN = 1 as ::core::ffi::c_int;
                            while GA_AN <= CGlobals::atomnum {
                                'port_c_scope_23772: {
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_23776: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_23780: {
                                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                'port_c_scope_23785: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_23789: {
                                                            'port_c_scope_23790: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_23794: {
                                                                        i1 = (k - *is2.offset(myid as isize)) * n2 + Anum + i
                                                                            - 1 as ::core::ffi::c_int;
                                                                        j1 = (k - *is2.offset(myid as isize)) * n2 + Bnum + j
                                                                            - 1 as ::core::ffi::c_int;
                                                                        match calc_flag {
                                                                            1 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset(j1 as isize)).r
                                                                                            + (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset(j1 as isize)).i);
                                                                            }
                                                                            2 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset((i1 + n) as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).r
                                                                                            + (*EVec1.offset((i1 + n) as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).i);
                                                                            }
                                                                            3 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).r
                                                                                            + (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).i);
                                                                            }
                                                                            4 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).i
                                                                                            - (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).r);
                                                                            }
                                                                            5 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset(j1 as isize)).i
                                                                                            - (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset(j1 as isize)).r);
                                                                            }
                                                                            6 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset((i1 + n) as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).i
                                                                                            - (*EVec1.offset((i1 + n) as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).r);
                                                                            }
                                                                            7 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset(j1 as isize)).r
                                                                                            + (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset(j1 as isize)).i) * *ko.offset(k as isize);
                                                                            }
                                                                            8 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset((i1 + n) as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).r
                                                                                            + (*EVec1.offset((i1 + n) as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).i)
                                                                                        * *ko.offset(k as isize);
                                                                            }
                                                                            9 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).r
                                                                                            + (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).i)
                                                                                        * *ko.offset(k as isize);
                                                                            }
                                                                            10 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += FermiF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).i
                                                                                            - (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).r)
                                                                                        * *ko.offset(k as isize);
                                                                            }
                                                                            11 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += diffF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset(j1 as isize)).r
                                                                                            + (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset(j1 as isize)).i);
                                                                            }
                                                                            12 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += diffF
                                                                                        * ((*EVec1.offset((i1 + n) as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).r
                                                                                            + (*EVec1.offset((i1 + n) as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).i);
                                                                            }
                                                                            _ => {}
                                                                        }
                                                                        p += 1;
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
                                GA_AN += 1;
                            }
                        }
                    }
                }
            }
            k += 1;
        }
    }
    MPI_Allreduce(
        DM1 as *const ::core::ffi::c_void,
        Work1 as *mut ::core::ffi::c_void,
        size_H1,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_23101: {
        i = 0 as ::core::ffi::c_int;
        while i < size_H1 {
            *DM1.offset(i as isize) = *Work1.offset(i as isize);
            i += 1;
        }
    }
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_23103: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_23122: {
                MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                ID = *CGlobals::G2ID.offset(GA_AN as isize);
                'port_c_scope_23128: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_23132: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            if myid == ID {
                                'port_c_scope_23139: {
                                    'port_c_scope_23175: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_23179: {
                                                'port_c_scope_23180: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_23184: {
                                                            match calc_flag {
                                                                1 => {
                                                                    *(*(*(*(*CDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                2 => {
                                                                    *(*(*(*(*CDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                3 => {
                                                                    *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                4 => {
                                                                    *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                5 => {
                                                                    *(*(*(*(*iDM0.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                6 => {
                                                                    *(*(*(*(*iDM0.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                7 => {
                                                                    *(*(*(*(*EDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                8 => {
                                                                    *(*(*(*(*EDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                9 => {
                                                                    *(*(*(*(*EDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                10 => {
                                                                    *(*(*(*(*EDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                11 => {
                                                                    *(*(*(*(*CGlobals::Partial_DM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                12 => {
                                                                    *(*(*(*(*CGlobals::Partial_DM
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                _ => {}
                                                            }
                                                            p += 1;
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
                                'port_c_scope_23140: {
                                    'port_c_scope_23141: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_23145: {
                                                'port_c_scope_23146: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_23150: {
                                                            p += 1;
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
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    dtime(&raw mut etime);
    return etime - stime;
}
#[no_mangle]
pub unsafe extern "C" fn Calc_ParDM_Cluster_non_collinear_ScaLAPACK(
    mut calc_flag: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut ko: *mut ::core::ffi::c_double,
    mut DM1: *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut EVec1: *mut dcomplex,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut windowF_Eps: ::core::ffi::c_double = 1.0e-13f64;
    let mut e: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut windowF: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    dtime(&raw mut stime);
    'port_c_scope_21803: {
        i = 0 as ::core::ffi::c_int;
        while i < size_H1 {
            'port_c_scope_22980: {
                *DM1.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_21804: {
        k = *is2.offset(myid as isize);
        while k <= *ie2.offset(myid as isize) {
            'port_c_scope_22273: {
                if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_22783: {
                        let mut in0: ::core::ffi::c_double = 0.;
                        let mut in1: ::core::ffi::c_double = 0.;
                        let mut out0: ::core::ffi::c_double = 0.;
                        let mut out1: ::core::ffi::c_double = 0.;
                        out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
                        in0 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize];
                        in1 = CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize];
                        out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
                        e = *ko.offset(k as isize);
                        windowF = weight_CWF2(e, CGlobals::ChemP, in0, in1, out0, out1);
                    }
                } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_22786: {
                        e = *ko.offset(k as isize);
                        b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
                        b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
                        e0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize]
                            + CGlobals::ChemP;
                        e1 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize]
                            + CGlobals::ChemP;
                        windowF = 1.0f64 / (exp(b0 * (e0 - e)) + 1.0f64)
                            * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                            + CGlobals::CWF_disentangling_smearing_bound;
                    }
                }
                if windowF_Eps < windowF {
                    'port_c_scope_22277: {
                        p = 0 as ::core::ffi::c_int;
                        'port_c_scope_22279: {
                            GA_AN = 1 as ::core::ffi::c_int;
                            while GA_AN <= CGlobals::atomnum {
                                'port_c_scope_22283: {
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_22287: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_22291: {
                                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                'port_c_scope_22296: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_22300: {
                                                            'port_c_scope_22301: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_22305: {
                                                                        i1 = (k - *is2.offset(myid as isize)) * n2 + Anum + i
                                                                            - 1 as ::core::ffi::c_int;
                                                                        j1 = (k - *is2.offset(myid as isize)) * n2 + Bnum + j
                                                                            - 1 as ::core::ffi::c_int;
                                                                        match calc_flag {
                                                                            1 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += windowF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset(j1 as isize)).r
                                                                                            + (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset(j1 as isize)).i);
                                                                            }
                                                                            2 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += windowF
                                                                                        * ((*EVec1.offset((i1 + n) as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).r
                                                                                            + (*EVec1.offset((i1 + n) as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).i);
                                                                            }
                                                                            3 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += windowF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).r
                                                                                            + (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).i);
                                                                            }
                                                                            4 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += windowF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).i
                                                                                            - (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).r);
                                                                            }
                                                                            5 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += windowF
                                                                                        * ((*EVec1.offset(i1 as isize)).r
                                                                                            * (*EVec1.offset(j1 as isize)).i
                                                                                            - (*EVec1.offset(i1 as isize)).i
                                                                                                * (*EVec1.offset(j1 as isize)).r);
                                                                            }
                                                                            6 => {
                                                                                *DM1.offset(p as isize)
                                                                                    += windowF
                                                                                        * ((*EVec1.offset((i1 + n) as isize)).r
                                                                                            * (*EVec1.offset((j1 + n) as isize)).i
                                                                                            - (*EVec1.offset((i1 + n) as isize)).i
                                                                                                * (*EVec1.offset((j1 + n) as isize)).r);
                                                                            }
                                                                            _ => {}
                                                                        }
                                                                        p += 1;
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
                                GA_AN += 1;
                            }
                        }
                    }
                }
            }
            k += 1;
        }
    }
    MPI_Allreduce(
        DM1 as *const ::core::ffi::c_void,
        Work1 as *mut ::core::ffi::c_void,
        size_H1,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    'port_c_scope_21806: {
        i = 0 as ::core::ffi::c_int;
        while i < size_H1 {
            *DM1.offset(i as isize) = *Work1.offset(i as isize);
            i += 1;
        }
    }
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_21808: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_21827: {
                MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                ID = *CGlobals::G2ID.offset(GA_AN as isize);
                'port_c_scope_21833: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_21837: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            if myid == ID {
                                'port_c_scope_21844: {
                                    'port_c_scope_21880: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_21884: {
                                                'port_c_scope_21885: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_21889: {
                                                            match calc_flag {
                                                                1 => {
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                2 => {
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                3 => {
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                4 => {
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                5 => {
                                                                    *(*(*(*(*CGlobals::iParDM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                6 => {
                                                                    *(*(*(*(*CGlobals::iParDM
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                }
                                                                _ => {}
                                                            }
                                                            p += 1;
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
                                'port_c_scope_21845: {
                                    'port_c_scope_21846: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_21850: {
                                                'port_c_scope_21851: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_21855: {
                                                            p += 1;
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
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Save_DOS_NonCol(
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut array0: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut SD: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut Re11: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut Re22: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut Re12: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut Im12: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut is3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul((n2 + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_float;
    is3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SD = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_float;
    Re11 = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_float;
    Re22 = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_float;
    Re12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_float;
    Im12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_float;
    if myid == Host_ID {
        'port_c_scope_18727: {
            strcpy(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b".Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_eig as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_18787: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
            strcpy(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b".Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
            fp_ev = fopen(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_ev.is_null() {
                'port_c_scope_18735: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_ev as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    iemin = n2;
    'port_c_scope_16530: {
        i = 1 as ::core::ffi::c_int;
        while i < n2 {
            if CGlobals::ChemP + CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize]
                < *ko.offset(i as isize)
                && (i - 1 as ::core::ffi::c_int) < iemin
            {
                iemin = i - 1 as ::core::ffi::c_int;
                break;
            } else {
                i += 1;
            }
        }
    }
    if iemin < 1 as ::core::ffi::c_int {
        iemin = 1 as ::core::ffi::c_int;
    }
    iemax = 1 as ::core::ffi::c_int;
    'port_c_scope_16533: {
        i = 1 as ::core::ffi::c_int;
        while i <= 2 as ::core::ffi::c_int * n {
            if CGlobals::ChemP + CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize]
                < *ko.offset(i as isize)
            {
                if iemax < i {
                    iemax = i;
                }
                break;
            } else {
                i += 1;
            }
        }
    }
    if iemax == 1 as ::core::ffi::c_int {
        iemax = MaxN;
    }
    if MaxN < iemax {
        iemax = MaxN;
    }
    if numprocs <= MaxN {
        'port_c_scope_18450: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_18519: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18541: {
                        *is3.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie3.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_18451: {
            'port_c_scope_18452: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_18487: {
                        *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_18453: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_18457: {
                        *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_16537: {
        p = iemin;
        while p <= iemax {
            'port_c_scope_17066: {
                if numprocs == 1 as ::core::ffi::c_int {
                    'port_c_scope_18220: {
                        'port_c_scope_18374: {
                            k = 0 as ::core::ffi::c_int;
                            while k < n2 {
                                'port_c_scope_18378: {
                                    m = (p - 1 as ::core::ffi::c_int) * n2 + k;
                                    *array0.offset((2 as ::core::ffi::c_int * k) as isize) =
                                        (*EVec1.offset(m as isize)).r as ::core::ffi::c_float;
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = (*EVec1.offset(m as isize)).i as ::core::ffi::c_float;
                                }
                                k += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_18221: {
                        po = 0 as ::core::ffi::c_int;
                        'port_c_scope_18223: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs {
                                if *is3.offset(ID as isize) <= p && p <= *ie3.offset(ID as isize) {
                                    po = 1 as ::core::ffi::c_int;
                                    ID0 = ID;
                                    break;
                                } else {
                                    ID += 1;
                                }
                            }
                        }
                        if myid == ID0 {
                            'port_c_scope_18249: {
                                'port_c_scope_18250: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < n2 {
                                        'port_c_scope_18254: {
                                            m = (p - *is3.offset(ID0 as isize)) * n2 + k;
                                            *array0
                                                .offset((2 as ::core::ffi::c_int * k) as isize) =
                                                (*EVec1.offset(m as isize)).r
                                                    as ::core::ffi::c_float;
                                            *array0.offset(
                                                (2 as ::core::ffi::c_int * k
                                                    + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ) = (*EVec1.offset(m as isize)).i
                                                as ::core::ffi::c_float;
                                        }
                                        k += 1;
                                    }
                                }
                            }
                        }
                        MPI_Bcast(
                            array0 as *mut ::core::ffi::c_void,
                            n2 * 2 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID0,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                }
                'port_c_scope_17068: {
                    i = 0 as ::core::ffi::c_int;
                    while i
                        < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                            * CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_18165: {
                            *Re11.offset(i as isize) = 0.0f32;
                            *Re22.offset(i as isize) = 0.0f32;
                            *Re12.offset(i as isize) = 0.0f32;
                            *Im12.offset(i as isize) = 0.0f32;
                        }
                        i += 1;
                    }
                }
                i_vec[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
                i_vec[1 as ::core::ffi::c_int as usize] = i_vec[2 as ::core::ffi::c_int as usize];
                i_vec[0 as ::core::ffi::c_int as usize] = i_vec[1 as ::core::ffi::c_int as usize];
                if myid == Host_ID {
                    fwrite(
                        &raw mut i_vec as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        3 as size_t,
                        fp_ev,
                    );
                }
                'port_c_scope_17071: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_17591: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_17596: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_17600: {
                                        'port_c_scope_17601: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_17605: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    Bnum = *MP.offset(GB_AN as isize);
                                                    'port_c_scope_17610: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_17614: {
                                                                *Re11.offset((Anum + i) as isize)
                                                                    += (*array0
                                                                        .offset(
                                                                            ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                * 2 as ::core::ffi::c_int) as isize,
                                                                        )
                                                                        * *array0
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int) as isize,
                                                                            )
                                                                        + *array0
                                                                            .offset(
                                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                                                                    as isize,
                                                                            )
                                                                            * *array0
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                        * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ))
                                                                        * *(*(*(*OLP0.offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_float;
                                                                *Re22.offset((Anum + i) as isize)
                                                                    += (*array0
                                                                        .offset(
                                                                            ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                * 2 as ::core::ffi::c_int + n2) as isize,
                                                                        )
                                                                        * *array0
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int + n2) as isize,
                                                                            )
                                                                        + *array0
                                                                            .offset(
                                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + n2)
                                                                                    as isize,
                                                                            )
                                                                            * *array0
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                        * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + n2)
                                                                                        as isize,
                                                                                ))
                                                                        * *(*(*(*OLP0.offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_float;
                                                                *Re12.offset((Anum + i) as isize)
                                                                    += (*array0
                                                                        .offset(
                                                                            ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                * 2 as ::core::ffi::c_int) as isize,
                                                                        )
                                                                        * *array0
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int + n2) as isize,
                                                                            )
                                                                        + *array0
                                                                            .offset(
                                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                                                                    as isize,
                                                                            )
                                                                            * *array0
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                        * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + n2)
                                                                                        as isize,
                                                                                ))
                                                                        * *(*(*(*OLP0.offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_float;
                                                                *Im12.offset((Anum + i) as isize)
                                                                    += -(*array0
                                                                        .offset(
                                                                            ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                * 2 as ::core::ffi::c_int) as isize,
                                                                        )
                                                                        * *array0
                                                                            .offset(
                                                                                ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int + n2)
                                                                                    as isize,
                                                                            )
                                                                        - *array0
                                                                            .offset(
                                                                                ((Anum + i - 1 as ::core::ffi::c_int)
                                                                                    * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                                                                                    as isize,
                                                                            )
                                                                            * *array0
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int)
                                                                                        * 2 as ::core::ffi::c_int + n2) as isize,
                                                                                ))
                                                                        * *(*(*(*OLP0.offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_float;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                LB_AN += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        MA_AN += 1;
                    }
                }
                MPI_Reduce(
                    Re11 as *const ::core::ffi::c_void,
                    array0 as *mut ::core::ffi::c_void,
                    n + 1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    Host_ID,
                    CGlobals::mpi_comm_level1,
                );
                'port_c_scope_17073: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= n {
                        *Re11.offset(i as isize) = *array0.offset(i as isize);
                        i += 1;
                    }
                }
                MPI_Reduce(
                    Re22 as *const ::core::ffi::c_void,
                    array0 as *mut ::core::ffi::c_void,
                    n + 1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    Host_ID,
                    CGlobals::mpi_comm_level1,
                );
                'port_c_scope_17075: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= n {
                        *Re22.offset(i as isize) = *array0.offset(i as isize);
                        i += 1;
                    }
                }
                MPI_Reduce(
                    Re12 as *const ::core::ffi::c_void,
                    array0 as *mut ::core::ffi::c_void,
                    n + 1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    Host_ID,
                    CGlobals::mpi_comm_level1,
                );
                'port_c_scope_17077: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= n {
                        *Re12.offset(i as isize) = *array0.offset(i as isize);
                        i += 1;
                    }
                }
                MPI_Reduce(
                    Im12 as *const ::core::ffi::c_void,
                    array0 as *mut ::core::ffi::c_void,
                    n + 1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    Host_ID,
                    CGlobals::mpi_comm_level1,
                );
                'port_c_scope_17079: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= n {
                        *Im12.offset(i as isize) = *array0.offset(i as isize);
                        i += 1;
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_17082: {
                        'port_c_scope_17083: {
                            GA_AN = 1 as ::core::ffi::c_int;
                            while GA_AN <= CGlobals::atomnum {
                                'port_c_scope_17103: {
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_17107: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_17111: {
                                                d0 = *Re11.offset((Anum + i) as isize)
                                                    as ::core::ffi::c_double;
                                                d1 = *Re22.offset((Anum + i) as isize)
                                                    as ::core::ffi::c_double;
                                                d2 = *Re12.offset((Anum + i) as isize)
                                                    as ::core::ffi::c_double;
                                                d3 = *Im12.offset((Anum + i) as isize)
                                                    as ::core::ffi::c_double;
                                                theta =
                                                    *CGlobals::Angle0_Spin.offset(GA_AN as isize);
                                                phi = *CGlobals::Angle1_Spin.offset(GA_AN as isize);
                                                sit = sin(theta);
                                                cot = cos(theta);
                                                sip = sin(phi);
                                                cop = cos(phi);
                                                tmp1 = 0.5f64 * (d0 + d1);
                                                tmp2 = 0.5f64 * cot * (d0 - d1);
                                                tmp3 = (d2 * cop - d3 * sip) * sit;
                                                *SD.offset(
                                                    (2 as ::core::ffi::c_int
                                                        * (Anum - 1 as ::core::ffi::c_int)
                                                        + i)
                                                        as isize,
                                                ) = (tmp1 + tmp2 + tmp3) as ::core::ffi::c_float;
                                                *SD.offset(
                                                    (2 as ::core::ffi::c_int
                                                        * (Anum - 1 as ::core::ffi::c_int)
                                                        + tnoA
                                                        + i)
                                                        as isize,
                                                ) = (tmp1 - tmp2 - tmp3) as ::core::ffi::c_float;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                GA_AN += 1;
                            }
                        }
                        fwrite(
                            SD.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_float
                                as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                            n2 as size_t,
                            fp_ev,
                        );
                    }
                }
            }
            p += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_16631: {
            fprintf(
                fp_eig,
                b"mode        1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"NonCol      1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"N           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                n,
            );
            fprintf(
                fp_eig,
                b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
            );
            fprintf(
                fp_eig,
                b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize],
                CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp_eig,
                b"Kgrid       %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            fprintf(
                fp_eig,
                b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::atomnum,
            );
            fprintf(
                fp_eig,
                b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16640: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_16961: {
                        fprintf(
                            fp_eig,
                            b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::WhatSpecies.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"\nWhatSpecies>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"SpeciesNum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::SpeciesNum,
            );
            fprintf(
                fp_eig,
                b"<Spe_Total_CNO\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16644: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_16910: {
                        fprintf(
                            fp_eig,
                            b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::Spe_Total_CNO.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"\nSpe_Total_CNO>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            MaxL = Supported_MaxL;
            fprintf(
                fp_eig,
                b"MaxL           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                Supported_MaxL,
            );
            fprintf(
                fp_eig,
                b"<Spe_Num_CBasis\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16649: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_16830: {
                        'port_c_scope_16831: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= MaxL {
                                'port_c_scope_16843: {
                                    fprintf(
                                        fp_eig,
                                        b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                        *(*CGlobals::Spe_Num_CBasis.offset(i as isize))
                                            .offset(l as isize),
                                    );
                                }
                                l += 1;
                            }
                        }
                        fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"Spe_Num_CBasis>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"ChemP       %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ChemP,
            );
            fprintf(
                fp_eig,
                b"<SpinAngle\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16653: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_16772: {
                        fprintf(
                            fp_eig,
                            b"%lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::Angle0_Spin.offset(i as isize),
                            *CGlobals::Angle1_Spin.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"SpinAngle>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"irange      %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                iemin,
                iemax,
            );
            fprintf(
                fp_eig,
                b"<Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16657: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= 1 as ::core::ffi::c_int {
                    'port_c_scope_16684: {
                        fprintf(
                            fp_eig,
                            b"%d %d %d \0" as *const u8 as *const ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        'port_c_scope_16686: {
                            ie = iemin;
                            while ie <= iemax {
                                'port_c_scope_16698: {
                                    fprintf(
                                        fp_eig,
                                        b"%lf \0" as *const u8 as *const ::core::ffi::c_char,
                                        *ko.offset(ie as isize),
                                    );
                                }
                                ie += 1;
                            }
                        }
                        fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    spin += 1;
                }
            }
            fprintf(
                fp_eig,
                b"Eigenvalues>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b"write eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"write eigenvectors\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    if myid == Host_ID {
        'port_c_scope_16605: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
            if !fp_ev.is_null() {
                fclose(fp_ev);
            }
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(is3 as *mut ::core::ffi::c_void);
    free(ie3 as *mut ::core::ffi::c_void);
    free(SD as *mut ::core::ffi::c_void);
    free(Re11 as *mut ::core::ffi::c_void);
    free(Re22 as *mut ::core::ffi::c_void);
    free(Re12 as *mut ::core::ffi::c_void);
    free(Im12 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Save_LCAO_NonCol(
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut HOMO: [::core::ffi::c_int; 2] = [0; 2];
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut array0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut is3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut operate: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n2 + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    is3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    if myid == Host_ID {
        'port_c_scope_16343: {
            sprintf(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"%s%s.lcao\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"ab\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp1.is_null() {
                'port_c_scope_16348: {
                    remove(&raw mut operate as *mut ::core::ffi::c_char);
                    fclose(fp1);
                    fp1 = fopen(
                        &raw mut operate as *mut ::core::ffi::c_char,
                        b"ab\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                }
            }
        }
    }
    iemin = n2;
    'port_c_scope_15625: {
        i = 1 as ::core::ffi::c_int;
        while i < n2 {
            if CGlobals::ChemP + CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize]
                < *ko.offset(i as isize)
                && (i - 1 as ::core::ffi::c_int) < iemin
            {
                iemin = i - 1 as ::core::ffi::c_int;
                break;
            } else {
                i += 1;
            }
        }
    }
    if iemin < 1 as ::core::ffi::c_int {
        iemin = 1 as ::core::ffi::c_int;
    }
    iemin = 1 as ::core::ffi::c_int;
    iemax = MaxN;
    'port_c_scope_15629: {
        i = 1 as ::core::ffi::c_int;
        while i <= MaxN {
            'port_c_scope_16195: {
                x = (*ko.offset(i as isize) - CGlobals::ChemP) * CGlobals::Beta;
                if x <= -max_x {
                    x = -max_x;
                }
                if max_x <= x {
                    x = max_x;
                }
                FermiF = 1.0f64 / (1.0f64 + exp(x));
                if 0.5f64 < FermiF {
                    HOMO[0 as ::core::ffi::c_int as usize] = i;
                }
            }
            i += 1;
        }
    }
    HOMO[1 as ::core::ffi::c_int as usize] = HOMO[0 as ::core::ffi::c_int as usize];
    if myid == Host_ID {
        'port_c_scope_16081: {
            fwrite(
                &raw mut n as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut MaxN as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut HOMO as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                2 as size_t,
                fp1,
            );
            fwrite(
                &raw mut CGlobals::SpinP_switch as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut CGlobals::Utot as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut CGlobals::Total_SpinSx as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut CGlobals::Total_SpinSy as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut CGlobals::Total_SpinSz as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp1,
            );
        }
    }
    if numprocs <= MaxN {
        'port_c_scope_15931: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_16000: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_16022: {
                        *is3.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie3.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_15932: {
            'port_c_scope_15933: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_15968: {
                        *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_15934: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_15938: {
                        *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_15633: {
        p = iemin;
        while p <= iemax {
            'port_c_scope_15678: {
                if numprocs == 1 as ::core::ffi::c_int {
                    'port_c_scope_15703: {
                        'port_c_scope_15855: {
                            k = 0 as ::core::ffi::c_int;
                            while k < n2 {
                                'port_c_scope_15859: {
                                    m = (p - 1 as ::core::ffi::c_int) * n2 + k;
                                    *array0.offset((2 as ::core::ffi::c_int * k) as isize) =
                                        (*EVec1.offset(m as isize)).r;
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = (*EVec1.offset(m as isize)).i;
                                }
                                k += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_15704: {
                        po = 0 as ::core::ffi::c_int;
                        'port_c_scope_15706: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs {
                                if *is3.offset(ID as isize) <= p && p <= *ie3.offset(ID as isize) {
                                    po = 1 as ::core::ffi::c_int;
                                    ID0 = ID;
                                    break;
                                } else {
                                    ID += 1;
                                }
                            }
                        }
                        if myid == ID0 {
                            'port_c_scope_15732: {
                                'port_c_scope_15733: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < n2 {
                                        'port_c_scope_15737: {
                                            m = (p - *is3.offset(ID0 as isize)) * n2 + k;
                                            *array0
                                                .offset((2 as ::core::ffi::c_int * k) as isize) =
                                                (*EVec1.offset(m as isize)).r;
                                            *array0.offset(
                                                (2 as ::core::ffi::c_int * k
                                                    + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ) = (*EVec1.offset(m as isize)).i;
                                        }
                                        k += 1;
                                    }
                                }
                            }
                        }
                        MPI_Bcast(
                            array0 as *mut ::core::ffi::c_void,
                            n2 * 2 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID0,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_15682: {
                        fwrite(
                            array0 as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            (n2 * 2 as ::core::ffi::c_int) as size_t,
                            fp1,
                        );
                    }
                }
            }
            p += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_15660: {
            if !fp1.is_null() {
                fclose(fp1);
            }
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(is3 as *mut ::core::ffi::c_void);
    free(ie3 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_XANES_NonCol(
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut EVec1: *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
) {
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut u1: ::core::ffi::c_int = 0;
    let mut u2: ::core::ffi::c_int = 0;
    let mut o1: ::core::ffi::c_int = 0;
    let mut Num_Excited_States: ::core::ffi::c_int = 0;
    let mut Num_Occupied_States: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut direction: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut spin0: ::core::ffi::c_int = 0;
    let mut spin1: ::core::ffi::c_int = 0;
    let mut spinstate: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut UMOmax: ::core::ffi::c_int = 0;
    let mut OMOmin: ::core::ffi::c_int = 0;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut operate: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut is3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ID1: ::core::ffi::c_int = 0;
    let mut SpinP_switch1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut MaxN1: ::core::ffi::c_int = 0;
    let mut Utot1: ::core::ffi::c_double = 0.;
    let mut Utot2: ::core::ffi::c_double = 0.;
    let mut Utot3: ::core::ffi::c_double = 0.;
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut sumxr: ::core::ffi::c_double = 0.;
    let mut sumxi: ::core::ffi::c_double = 0.;
    let mut sumyr: ::core::ffi::c_double = 0.;
    let mut sumyi: ::core::ffi::c_double = 0.;
    let mut sumzr: ::core::ffi::c_double = 0.;
    let mut sumzi: ::core::ffi::c_double = 0.;
    let mut tmpr: ::core::ffi::c_double = 0.;
    let mut tmpi: ::core::ffi::c_double = 0.;
    let mut array0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Z: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Ax: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Ay: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Az: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Cluster_HOMO1: [::core::ffi::c_int; 2] = [0; 2];
    let mut Num_XANES_Out: ::core::ffi::c_int = 0;
    let mut numex: ::core::ffi::c_int = 0;
    let mut ind2ind: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut XANES_Out: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut XANES_Res: [::core::ffi::c_double; 10] = [0.; 10];
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_15501: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"               Calculation of XANES spectrum            \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    array0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((n2 + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    is3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    C2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n2 as size_t)
            .wrapping_mul(MaxN as size_t),
    ) as *mut dcomplex;
    iemin = 1 as ::core::ffi::c_int;
    iemax = MaxN;
    if numprocs <= MaxN {
        'port_c_scope_15290: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_15359: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_15381: {
                        *is3.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie3.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_15291: {
            'port_c_scope_15292: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_15327: {
                        *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_15293: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_15297: {
                        *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie3.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_11198: {
        p = iemin;
        while p <= iemax {
            'port_c_scope_14996: {
                if numprocs == 1 as ::core::ffi::c_int {
                    'port_c_scope_15067: {
                        'port_c_scope_15215: {
                            k = 0 as ::core::ffi::c_int;
                            while k < n2 {
                                'port_c_scope_15219: {
                                    m = (p - 1 as ::core::ffi::c_int) * n2 + k;
                                    *array0.offset((2 as ::core::ffi::c_int * k) as isize) =
                                        (*EVec1.offset(m as isize)).r;
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = (*EVec1.offset(m as isize)).i;
                                }
                                k += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_15068: {
                        po = 0 as ::core::ffi::c_int;
                        'port_c_scope_15070: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs {
                                if *is3.offset(ID as isize) <= p && p <= *ie3.offset(ID as isize) {
                                    po = 1 as ::core::ffi::c_int;
                                    ID0 = ID;
                                    break;
                                } else {
                                    ID += 1;
                                }
                            }
                        }
                        if myid == ID0 {
                            'port_c_scope_15096: {
                                'port_c_scope_15097: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < n2 {
                                        'port_c_scope_15101: {
                                            m = (p - *is3.offset(ID0 as isize)) * n2 + k;
                                            *array0
                                                .offset((2 as ::core::ffi::c_int * k) as isize) =
                                                (*EVec1.offset(m as isize)).r;
                                            *array0.offset(
                                                (2 as ::core::ffi::c_int * k
                                                    + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ) = (*EVec1.offset(m as isize)).i;
                                        }
                                        k += 1;
                                    }
                                }
                            }
                        }
                        MPI_Bcast(
                            array0 as *mut ::core::ffi::c_void,
                            n2 * 2 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID0,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                }
                'port_c_scope_14998: {
                    k = 0 as ::core::ffi::c_int;
                    while k < n2 {
                        'port_c_scope_15002: {
                            (*C2.offset(((p - iemin) * n2 + k) as isize)).r =
                                *array0.offset((2 as ::core::ffi::c_int * k) as isize);
                            (*C2.offset(((p - iemin) * n2 + k) as isize)).i = *array0.offset(
                                (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int) as isize,
                            );
                        }
                        k += 1;
                    }
                }
            }
            p += 1;
        }
    }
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
        'port_c_scope_14835: {
            fread(
                &raw mut n1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fread(
                &raw mut MaxN1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fread(
                &raw mut Cluster_HOMO1 as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                2 as size_t,
                fp1,
            );
            fread(
                &raw mut SpinP_switch1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fread(
                &raw mut Utot1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp1,
            );
            C1 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(n2 as size_t)
                    .wrapping_mul(MaxN1 as size_t),
            ) as *mut dcomplex;
            fread(
                C1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<dcomplex>() as size_t,
                (n2 * MaxN1) as size_t,
                fp1,
            );
            fclose(fp1);
        }
    } else {
        'port_c_scope_14836: {
            if myid == Host_ID {
                printf(
                    b"Could not find the xanes.gs.file: %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut operate as *mut ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    OLPmo = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_11202: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_14584: {
                let fresh0 = &raw mut *OLPmo.offset(direction as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_14587: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_14591: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_14745: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_14746: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh1 = &raw mut *(*OLPmo.offset(direction as isize))
                                .offset(Mc_AN as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_14594: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_14598: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_14666: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_14667: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh2 = &raw mut *(*(*OLPmo
                                            .offset(direction as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh2 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_14601: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_14605: {
                                                    let fresh3 = &raw mut *(*(*(*OLPmo
                                                        .offset(direction as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh3 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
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
            direction += 1;
        }
    }
    Calc_OLPmo(OLPmo);
    MP2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_11206: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_14517: {
                *MP2.offset(Gc_AN as isize) = p;
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                p += tno0;
            }
            Gc_AN += 1;
        }
    }
    p = CGlobals::HOMO_XANES[0 as ::core::ffi::c_int as usize];
    UMOmax = p;
    'port_c_scope_11209: {
        k = p + 1 as ::core::ffi::c_int;
        while k <= MaxN {
            'port_c_scope_14468: {
                if *ko.offset(k as isize) - *ko.offset(p as isize) < CGlobals::xanes_energy_range {
                    UMOmax = k;
                }
            }
            k += 1;
        }
    }
    OMOmin = p - 1 as ::core::ffi::c_int;
    'port_c_scope_11211: {
        k = p - 1 as ::core::ffi::c_int;
        while 1 as ::core::ffi::c_int <= k {
            'port_c_scope_14425: {
                if *ko.offset(p as isize) - *ko.offset(k as isize) < CGlobals::xanes_energy_range {
                    OMOmin = k;
                }
            }
            k -= 1;
        }
    }
    p = CGlobals::HOMO_XANES[0 as ::core::ffi::c_int as usize];
    Num_Excited_States = UMOmax - p;
    Num_Occupied_States = p - OMOmin;
    Num_XANES_Out = Num_Excited_States;
    XANES_Out = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Num_XANES_Out as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11217: {
        i = 0 as ::core::ffi::c_int;
        while i < Num_XANES_Out {
            'port_c_scope_14360: {
                let fresh4 = &raw mut *XANES_Out.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(10 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Z = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(UMOmax as size_t)
            .wrapping_mul(UMOmax as size_t),
    ) as *mut dcomplex;
    Ax = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(UMOmax as size_t)
            .wrapping_mul(UMOmax as size_t),
    ) as *mut dcomplex;
    Ay = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(UMOmax as size_t)
            .wrapping_mul(UMOmax as size_t),
    ) as *mut dcomplex;
    Az = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(UMOmax as size_t)
            .wrapping_mul(UMOmax as size_t),
    ) as *mut dcomplex;
    ind2ind = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(UMOmax as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_11223: {
        ii = 0 as ::core::ffi::c_int;
        while ii < UMOmax {
            'port_c_scope_13405: {
                'port_c_scope_13406: {
                    jj = 0 as ::core::ffi::c_int;
                    while jj < UMOmax {
                        'port_c_scope_13410: {
                            sumr = 0.0f64;
                            sumi = 0.0f64;
                            sumxr = 0.0f64;
                            sumxi = 0.0f64;
                            sumyr = 0.0f64;
                            sumyi = 0.0f64;
                            sumzr = 0.0f64;
                            sumzi = 0.0f64;
                            'port_c_scope_13419: {
                                Mc_AN = 1 as ::core::ffi::c_int;
                                while Mc_AN <= CGlobals::Matomnum {
                                    'port_c_scope_13561: {
                                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        TNO1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                        Anum = *MP2.offset(Gc_AN as isize);
                                        'port_c_scope_13566: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_13570: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    Rn = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                    Hwan = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    TNO2 = *CGlobals::Spe_Total_CNO
                                                        .offset(Hwan as isize);
                                                    Bnum = *MP2.offset(Gh_AN as isize);
                                                    'port_c_scope_13576: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < TNO1 {
                                                            'port_c_scope_13580: {
                                                                ia = Anum + i;
                                                                'port_c_scope_13582: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < TNO2 {
                                                                        'port_c_scope_13586: {
                                                                            jb = Bnum + j;
                                                                            tmpr =
                                                                                (*C1.offset(
                                                                                    (n2 * ii + ia)
                                                                                        as isize,
                                                                                ))
                                                                                .r * (*C2.offset(
                                                                                    (n2 * jj + jb)
                                                                                        as isize,
                                                                                ))
                                                                                .r + (*C1.offset(
                                                                                    (n2 * ii + ia)
                                                                                        as isize,
                                                                                ))
                                                                                .i * (*C2
                                                                                    .offset(
                                                                                    (n2 * jj + jb)
                                                                                        as isize,
                                                                                ))
                                                                                .i + (*C1.offset(
                                                                                    (n2 * ii
                                                                                        + (ia + n))
                                                                                        as isize,
                                                                                ))
                                                                                .r * (*C2
                                                                                    .offset(
                                                                                    (n2 * jj
                                                                                        + (jb + n))
                                                                                        as isize,
                                                                                ))
                                                                                .r + (*C1.offset(
                                                                                    (n2 * ii
                                                                                        + (ia + n))
                                                                                        as isize,
                                                                                ))
                                                                                .i * (*C2
                                                                                    .offset(
                                                                                    (n2 * jj
                                                                                        + (jb + n))
                                                                                        as isize,
                                                                                ))
                                                                                .i;
                                                                            tmpi =
                                                                                (*C1.offset(
                                                                                    (n2 * ii + ia)
                                                                                        as isize,
                                                                                ))
                                                                                .r * (*C2.offset(
                                                                                    (n2 * jj + jb)
                                                                                        as isize,
                                                                                ))
                                                                                .i - (*C1.offset(
                                                                                    (n2 * ii + ia)
                                                                                        as isize,
                                                                                ))
                                                                                .i * (*C2
                                                                                    .offset(
                                                                                    (n2 * jj + jb)
                                                                                        as isize,
                                                                                ))
                                                                                .r + (*C1.offset(
                                                                                    (n2 * ii
                                                                                        + (ia + n))
                                                                                        as isize,
                                                                                ))
                                                                                .r * (*C2
                                                                                    .offset(
                                                                                    (n2 * jj
                                                                                        + (jb + n))
                                                                                        as isize,
                                                                                ))
                                                                                .i - (*C1.offset(
                                                                                    (n2 * ii
                                                                                        + (ia + n))
                                                                                        as isize,
                                                                                ))
                                                                                .i * (*C2
                                                                                    .offset(
                                                                                    (n2 * jj
                                                                                        + (jb + n))
                                                                                        as isize,
                                                                                ))
                                                                                .r;
                                                                            sumr
                                                                                += tmpr
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                            sumi
                                                                                += tmpi
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                            sumxr
                                                                                += tmpr
                                                                                    * *(*(*(*(*OLPmo.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                            sumxi
                                                                                += tmpi
                                                                                    * *(*(*(*(*OLPmo.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                            sumyr
                                                                                += tmpr
                                                                                    * *(*(*(*(*OLPmo.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                            sumyi
                                                                                += tmpi
                                                                                    * *(*(*(*(*OLPmo.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                            sumzr
                                                                                += tmpr
                                                                                    * *(*(*(*(*OLPmo.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                            sumzi
                                                                                += tmpi
                                                                                    * *(*(*(*(*OLPmo.offset(2 as ::core::ffi::c_int as isize))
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
                            (*Z.offset((UMOmax * jj + ii) as isize)).r = sumr;
                            (*Z.offset((UMOmax * jj + ii) as isize)).i = sumi;
                            (*Ax.offset((UMOmax * jj + ii) as isize)).r = sumxr;
                            (*Ax.offset((UMOmax * jj + ii) as isize)).i = sumxi;
                            (*Ay.offset((UMOmax * jj + ii) as isize)).r = sumyr;
                            (*Ay.offset((UMOmax * jj + ii) as isize)).i = sumyi;
                            (*Az.offset((UMOmax * jj + ii) as isize)).r = sumzr;
                            (*Az.offset((UMOmax * jj + ii) as isize)).i = sumzi;
                        }
                        jj += 1;
                    }
                }
            }
            ii += 1;
        }
    }
    MPI_Allreduce(
        MPI_IN_PLACE,
        Z as *mut ::core::ffi::c_void,
        UMOmax * UMOmax * 2 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        MPI_IN_PLACE,
        Ax as *mut ::core::ffi::c_void,
        UMOmax * UMOmax * 2 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        MPI_IN_PLACE,
        Ay as *mut ::core::ffi::c_void,
        UMOmax * UMOmax * 2 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        MPI_IN_PLACE,
        Az as *mut ::core::ffi::c_void,
        UMOmax * UMOmax * 2 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    p = CGlobals::HOMO_XANES[0 as ::core::ffi::c_int as usize];
    Num_Excited_States = UMOmax - p;
    Utot2 = CGlobals::Utot;
    'port_c_scope_11231: {
        k = myid;
        while k < Num_Excited_States {
            'port_c_scope_11804: {
                if myid == Host_ID {
                    'port_c_scope_13212: {
                        printf(
                            b"Calc... myid=%2d %4d/%4d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid,
                            k + 1 as ::core::ffi::c_int,
                            Num_Excited_States,
                        );
                        fflush(CGlobals::stdout);
                    }
                }
                'port_c_scope_11806: {
                    i = 0 as ::core::ffi::c_int;
                    while i < p - 1 as ::core::ffi::c_int {
                        'port_c_scope_13190: {
                            *ind2ind.offset(i as isize) = i;
                        }
                        i += 1;
                    }
                }
                *ind2ind.offset((p - 1 as ::core::ffi::c_int) as isize) =
                    p - 1 as ::core::ffi::c_int + k;
                Utot3 = Utot2 + *ko.offset((p + k) as isize) - *ko.offset(p as isize);
                Calc_Oscillator_Strength(
                    n,
                    n2,
                    UMOmax,
                    &raw mut CGlobals::HOMO_XANES as *mut ::core::ffi::c_int,
                    MP2,
                    ind2ind,
                    C1,
                    C2,
                    Z,
                    Ax,
                    Ay,
                    Az,
                    Utot1,
                    Utot3,
                    &raw mut XANES_Res as *mut ::core::ffi::c_double,
                );
                *(*XANES_Out.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    XANES_Res[0 as ::core::ffi::c_int as usize];
                *(*XANES_Out.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    XANES_Res[1 as ::core::ffi::c_int as usize];
                *(*XANES_Out.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    XANES_Res[2 as ::core::ffi::c_int as usize];
                *(*XANES_Out.offset(k as isize)).offset(3 as ::core::ffi::c_int as isize) =
                    XANES_Res[3 as ::core::ffi::c_int as usize];
                *(*XANES_Out.offset(k as isize)).offset(4 as ::core::ffi::c_int as isize) =
                    XANES_Res[4 as ::core::ffi::c_int as usize];
            }
            k += numprocs;
        }
    }
    'port_c_scope_11232: {
        k = 0 as ::core::ffi::c_int;
        while k < Num_Excited_States {
            'port_c_scope_11750: {
                ID = k % numprocs;
                MPI_Bcast(
                    (*XANES_Out.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    5 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            k += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_11597: {
            sprintf(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"%s%s.xanes\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp1.is_null() {
                'port_c_scope_11601: {
                    setvbuf(
                        fp1,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp1,
                        b"#1: Excitation energy (eV) #2: Oscillator Strength (OS) #3: x-comp. of OS #4: y-comp. of OS #5: z-comp. of OS\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(fp1, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_11605: {
                        i = 0 as ::core::ffi::c_int;
                        while i < Num_XANES_Out {
                            'port_c_scope_11616: {
                                fprintf(
                                    fp1,
                                    b"%15.12f %15.12f %15.12f %15.12f %15.12f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize),
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(4 as ::core::ffi::c_int as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fclose(fp1);
                }
            }
        }
    }
    'port_c_scope_11234: {
        i = 0 as ::core::ffi::c_int;
        while i < Num_XANES_Out {
            'port_c_scope_11575: {
                free(*XANES_Out.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(XANES_Out as *mut ::core::ffi::c_void);
    free(Z as *mut ::core::ffi::c_void);
    free(Ax as *mut ::core::ffi::c_void);
    free(Ay as *mut ::core::ffi::c_void);
    free(Az as *mut ::core::ffi::c_void);
    free(ind2ind as *mut ::core::ffi::c_void);
    free(MP2 as *mut ::core::ffi::c_void);
    free(C2 as *mut ::core::ffi::c_void);
    free(C1 as *mut ::core::ffi::c_void);
    free(array0 as *mut ::core::ffi::c_void);
    free(is3 as *mut ::core::ffi::c_void);
    free(ie3 as *mut ::core::ffi::c_void);
    'port_c_scope_11247: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_11267: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_11269: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_11285: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_11425: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_11426: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_11287: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_11307: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_11368: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_11369: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_11309: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_11333: {
                                                    free(
                                                        *(*(*(*OLPmo.offset(direction as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*OLPmo.offset(direction as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*OLPmo.offset(direction as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*OLPmo.offset(direction as isize) as *mut ::core::ffi::c_void);
            }
            direction += 1;
        }
    }
    free(OLPmo as *mut ::core::ffi::c_void);
    OLPmo = ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
}
unsafe extern "C" fn Calc_Oscillator_Strength(
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut UMOmax: ::core::ffi::c_int,
    mut Nocc: *mut ::core::ffi::c_int,
    mut MP2: *mut ::core::ffi::c_int,
    mut ind2ind: *mut ::core::ffi::c_int,
    mut Z0: *mut dcomplex,
    mut A: *mut dcomplex,
    mut Z: *mut dcomplex,
    mut Ax: *mut dcomplex,
    mut Ay: *mut dcomplex,
    mut Az: *mut dcomplex,
    mut Utot1: ::core::ffi::c_double,
    mut Utot2: ::core::ffi::c_double,
    mut XANES_Res: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ja: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut os: ::core::ffi::c_double = 0.;
    let mut osx: ::core::ffi::c_double = 0.;
    let mut osy: ::core::ffi::c_double = 0.;
    let mut osz: ::core::ffi::c_double = 0.;
    let mut p2: ::core::ffi::c_double = 0.;
    let mut px2: ::core::ffi::c_double = 0.;
    let mut py2: ::core::ffi::c_double = 0.;
    let mut pz2: ::core::ffi::c_double = 0.;
    let mut fsumr: ::core::ffi::c_double = 0.;
    let mut fsumi: ::core::ffi::c_double = 0.;
    let mut tmpr: ::core::ffi::c_double = 0.;
    let mut tmpi: ::core::ffi::c_double = 0.;
    let mut tmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut det: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut allsum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    dtime(&raw mut stime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_11955: {
        jj = 0 as ::core::ffi::c_int;
        while jj < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
            'port_c_scope_13011: {
                j = *ind2ind.offset(jj as isize);
                'port_c_scope_13013: {
                    ii = 0 as ::core::ffi::c_int;
                    while ii < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                        'port_c_scope_13017: {
                            (*Z0.offset(
                                (*Nocc.offset(0 as ::core::ffi::c_int as isize) * jj + ii) as isize,
                            ))
                            .r = (*Z.offset((UMOmax * j + ii) as isize)).r;
                            (*Z0.offset(
                                (*Nocc.offset(0 as ::core::ffi::c_int as isize) * jj + ii) as isize,
                            ))
                            .i = (*Z.offset((UMOmax * j + ii) as isize)).i;
                        }
                        ii += 1;
                    }
                }
            }
            jj += 1;
        }
    }
    det = Lapack_LU_Zinverse(*Nocc.offset(0 as ::core::ffi::c_int as isize), Z0);
    'port_c_scope_11957: {
        i = 0 as ::core::ffi::c_int;
        while i < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
            'port_c_scope_12549: {
                'port_c_scope_12550: {
                    j = 0 as ::core::ffi::c_int;
                    while j < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                        'port_c_scope_12554: {
                            tmpr = (*Z0.offset(
                                (*Nocc.offset(0 as ::core::ffi::c_int as isize) * j + i) as isize,
                            ))
                            .r;
                            tmpi = (*Z0.offset(
                                (*Nocc.offset(0 as ::core::ffi::c_int as isize) * j + i) as isize,
                            ))
                            .i;
                            (*Z0.offset(
                                (*Nocc.offset(0 as ::core::ffi::c_int as isize) * j + i) as isize,
                            ))
                            .r = tmpr * det.r - tmpi * det.i;
                            (*Z0.offset(
                                (*Nocc.offset(0 as ::core::ffi::c_int as isize) * j + i) as isize,
                            ))
                            .i = tmpr * det.i + tmpi * det.r;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11958: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_12101: {
                'port_c_scope_12102: {
                    ii = 0 as ::core::ffi::c_int;
                    while ii < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                        'port_c_scope_12348: {
                            if k == 0 as ::core::ffi::c_int {
                                'port_c_scope_12351: {
                                    'port_c_scope_12472: {
                                        jj = 0 as ::core::ffi::c_int;
                                        while jj < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                                            'port_c_scope_12476: {
                                                j = *ind2ind.offset(jj as isize);
                                                *A.offset(
                                                    (*Nocc.offset(0 as ::core::ffi::c_int as isize)
                                                        * ii
                                                        + jj)
                                                        as isize,
                                                ) = *Ax.offset((UMOmax * j + ii) as isize);
                                            }
                                            jj += 1;
                                        }
                                    }
                                }
                            } else if k == 1 as ::core::ffi::c_int {
                                'port_c_scope_12354: {
                                    'port_c_scope_12416: {
                                        jj = 0 as ::core::ffi::c_int;
                                        while jj < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                                            'port_c_scope_12420: {
                                                j = *ind2ind.offset(jj as isize);
                                                *A.offset(
                                                    (*Nocc.offset(0 as ::core::ffi::c_int as isize)
                                                        * ii
                                                        + jj)
                                                        as isize,
                                                ) = *Ay.offset((UMOmax * j + ii) as isize);
                                            }
                                            jj += 1;
                                        }
                                    }
                                }
                            } else if k == 2 as ::core::ffi::c_int {
                                'port_c_scope_12357: {
                                    'port_c_scope_12358: {
                                        jj = 0 as ::core::ffi::c_int;
                                        while jj < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                                            'port_c_scope_12362: {
                                                j = *ind2ind.offset(jj as isize);
                                                *A.offset(
                                                    (*Nocc.offset(0 as ::core::ffi::c_int as isize)
                                                        * ii
                                                        + jj)
                                                        as isize,
                                                ) = *Az.offset((UMOmax * j + ii) as isize);
                                            }
                                            jj += 1;
                                        }
                                    }
                                }
                            }
                        }
                        ii += 1;
                    }
                }
                fsumr = 0.0f64;
                fsumi = 0.0f64;
                'port_c_scope_12105: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                        'port_c_scope_12169: {
                            'port_c_scope_12170: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *Nocc.offset(0 as ::core::ffi::c_int as isize) {
                                    'port_c_scope_12174: {
                                        fsumr += (*A.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .r * (*Z0.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .r - (*A.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .i * (*Z0.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .i;
                                        fsumi += (*A.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .r * (*Z0.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .i + (*A.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .i * (*Z0.offset(
                                            (*Nocc.offset(0 as ::core::ffi::c_int as isize) * i + j)
                                                as isize,
                                        ))
                                        .r;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if k == 0 as ::core::ffi::c_int {
                    px2 = fsumr * fsumr + fsumi * fsumi;
                } else if k == 1 as ::core::ffi::c_int {
                    py2 = fsumr * fsumr + fsumi * fsumi;
                } else if k == 2 as ::core::ffi::c_int {
                    pz2 = fsumr * fsumr + fsumi * fsumi;
                }
            }
            k += 1;
        }
    }
    p2 = px2 + py2 + pz2;
    os = p2 / fabs(Utot1 - Utot2);
    osx = px2 / fabs(Utot1 - Utot2);
    osy = py2 / fabs(Utot1 - Utot2);
    osz = pz2 / fabs(Utot1 - Utot2);
    *XANES_Res.offset(0 as ::core::ffi::c_int as isize) = fabs(Utot1 - Utot2) * 27.2113845f64;
    *XANES_Res.offset(1 as ::core::ffi::c_int as isize) = os;
    *XANES_Res.offset(2 as ::core::ffi::c_int as isize) = osx;
    *XANES_Res.offset(3 as ::core::ffi::c_int as isize) = osy;
    *XANES_Res.offset(4 as ::core::ffi::c_int as isize) = osz;
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Lapack_LU_Zinverse(
    mut n: ::core::ffi::c_int,
    mut A: *mut dcomplex,
) -> dcomplex {
    static mut thisprogram: *mut ::core::ffi::c_char = b"Lapack_LU_inverse\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut det: dcomplex = dcomplex { r: 0., i: 0. };
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    ipiv =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n as size_t))
            as *mut ::core::ffi::c_int;
    zgetrf_(&raw mut n, &raw mut n, A, &raw mut n, ipiv, &raw mut info);
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_12957: {
            printf(
                b"zgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
                thisprogram,
            );
        }
    }
    det.r = 1.0f64;
    det.i = 0.0f64;
    'port_c_scope_12707: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_12847: {
                tmp = det;
                det.r = tmp.r * (*A.offset((n * i + i) as isize)).r
                    - tmp.i * (*A.offset((n * i + i) as isize)).i;
                det.i = tmp.r * (*A.offset((n * i + i) as isize)).i
                    + tmp.i * (*A.offset((n * i + i) as isize)).r;
            }
            i += 1;
        }
    }
    'port_c_scope_12708: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_12805: {
                if *ipiv.offset(i as isize) != i + 1 as ::core::ffi::c_int {
                    'port_c_scope_12808: {
                        det.r = -det.r;
                        det.i = -det.i;
                    }
                }
            }
            i += 1;
        }
    }
    lwork = 4 as ::core::ffi::c_int * n;
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    zgetri_(
        &raw mut n,
        A,
        &raw mut n,
        ipiv,
        work,
        &raw mut lwork,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_12734: {
            printf(
                b"zgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
                thisprogram,
            );
        }
    }
    free(work as *mut ::core::ffi::c_void);
    free(ipiv as *mut ::core::ffi::c_void);
    return det;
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
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_float: ompi_predefined_datatype_t;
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
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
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
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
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
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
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
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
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
        pub(super) static mut Uele1: ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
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
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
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
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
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
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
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
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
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
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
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
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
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
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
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
        pub(super) static mut Av_num: ::core::ffi::c_int;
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
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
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
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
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
        pub(super) static mut Solver: ::core::ffi::c_int;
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
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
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
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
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
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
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
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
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
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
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
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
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
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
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
        pub(super) static mut EGAC_Rp: *mut dcomplex;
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
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Scheme: ::core::ffi::c_int;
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
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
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
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NHO_fileout: ::core::ffi::c_int;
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
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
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
        pub(super) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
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
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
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
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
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
