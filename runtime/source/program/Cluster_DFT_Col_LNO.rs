// Original source: source/Cluster_DFT_Col_LNO.c.
// /**********************************************************************************
//   Cluster_DFT_Col_LNO.c:
//
//   Cluster_DFT_Col_LNO.c is a subroutine to perform a cluster collinear calculation,
//   where overlap and Hamiltonian matrices are contracted by localized natural atomic
//   orbitals (LNOs).
//
//   Log of Cluster_DFT_Col_LNO.c:
//
//   02/Nov./2023  Released by T. Ozaki
//
// **********************************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    fn Overlap_Cluster_LNO_Ss(
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Ss: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        spin: ::core::ffi::c_int,
        myworld1: ::core::ffi::c_int,
    );
    fn Hamiltonian_Cluster_Hs(
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        spin: ::core::ffi::c_int,
        myworld1: ::core::ffi::c_int,
    );
    fn port_FermiFunc_scalar(
        x: ::core::ffi::c_double,
        spin: ::core::ffi::c_int,
        orb: ::core::ffi::c_int,
        index: *mut ::core::ffi::c_int,
        popn: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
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
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_Col_LNO(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut TNum_LNOs: ::core::ffi::c_int,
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
    mut Ss_LNO: *mut *mut ::core::ffi::c_double,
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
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
    'port_c_scope_10864: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_17836: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    if numprocs1 <= TNum_LNOs {
        'port_c_scope_17685: {
            av_num = TNum_LNOs as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            'port_c_scope_17754: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_17776: {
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
            *ie1.offset((numprocs1 - 1 as ::core::ffi::c_int) as isize) = TNum_LNOs;
        }
    } else {
        'port_c_scope_17686: {
            'port_c_scope_17687: {
                ID = 0 as ::core::ffi::c_int;
                while ID < TNum_LNOs {
                    'port_c_scope_17722: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_17688: {
                ID = TNum_LNOs;
                while ID < numprocs1 {
                    'port_c_scope_17692: {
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
        'port_c_scope_17172: {
            if SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 == 1 as ::core::ffi::c_int {
                'port_c_scope_17627: {
                    Overlap_Cluster_LNO_Ss(
                        CntOLP,
                        Cs,
                        MP,
                        0 as ::core::ffi::c_int,
                        0 as ::core::ffi::c_int,
                    );
                }
            } else {
                'port_c_scope_17628: {
                    'port_c_scope_17629: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_17633: {
                                Overlap_Cluster_LNO_Ss(CntOLP, Cs, MP, spin, myworld1);
                            }
                            spin += 1;
                        }
                    }
                }
            }
            spin = myworld1;
            loop {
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
                    'port_c_scope_17482: {
                        solve_evp_real_(
                            &raw mut TNum_LNOs,
                            &raw mut TNum_LNOs,
                            Cs,
                            &raw mut CGlobals::na_rows,
                            (*ko.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            *Ss_LNO.offset(spin as isize),
                            &raw mut CGlobals::na_rows,
                            &raw mut CGlobals::nblk,
                            &raw mut mpi_comm_rows_int,
                            &raw mut mpi_comm_cols_int,
                        );
                    }
                } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                    'port_c_scope_17485: {
                        let mut mpiworld: ::core::ffi::c_int = 0;
                        mpiworld = MPI_Comm_c2f(*MPI_CommWD1.offset(myworld1 as isize));
                        elpa_solve_evp_real_2stage_double_impl_(
                            &raw mut TNum_LNOs,
                            &raw mut TNum_LNOs,
                            Cs,
                            &raw mut CGlobals::na_rows,
                            (*ko.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            *Ss_LNO.offset(spin as isize),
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
                    'port_c_scope_17425: {
                        'port_c_scope_17426: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= TNum_LNOs {
                                'port_c_scope_17430: {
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
                'port_c_scope_17184: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= TNum_LNOs {
                        'port_c_scope_17392: {
                            if *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize)
                                < 0.0f64
                            {
                                *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(l as isize) = 1.0e-10f64;
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_17185: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= TNum_LNOs {
                        'port_c_scope_17356: {
                            *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize) =
                                1.0f64
                                    / sqrt(
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(l as isize),
                                    );
                        }
                        l += 1;
                    }
                }
                'port_c_scope_17186: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows {
                        'port_c_scope_17249: {
                            'port_c_scope_17250: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::na_cols {
                                    'port_c_scope_17254: {
                                        jg = CGlobals::np_cols
                                            * CGlobals::nblk
                                            * (j / CGlobals::nblk)
                                            + j % CGlobals::nblk
                                            + (CGlobals::np_cols + CGlobals::my_pcol)
                                                % CGlobals::np_cols
                                                * CGlobals::nblk
                                            + 1 as ::core::ffi::c_int;
                                        *(*Ss_LNO.offset(spin as isize))
                                            .offset((j * CGlobals::na_rows + i) as isize) =
                                            *(*Ss_LNO.offset(spin as isize))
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
                if !(SpinP_switch == 1 as ::core::ffi::c_int
                    && numprocs0 == 1 as ::core::ffi::c_int
                    && spin == 0 as ::core::ffi::c_int)
                {
                    break;
                }
                spin += 1;
                Overlap_Cluster_LNO_Ss(CntOLP, Cs, MP, spin, spin);
            }
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 == 1 as ::core::ffi::c_int {
        'port_c_scope_17115: {
            Overlap_Cluster_LNO_Ss(
                *nh.offset(0 as ::core::ffi::c_int as isize),
                Hs,
                MP,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    } else {
        'port_c_scope_17116: {
            'port_c_scope_17117: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_17121: {
                        Overlap_Cluster_LNO_Ss(*nh.offset(spin as isize), Hs, MP, spin, myworld1);
                    }
                    spin += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_17052: {
            MaxN = TNum_LNOs;
        }
    } else {
        'port_c_scope_17053: {
            lumos = TNum_LNOs as ::core::ffi::c_double * 0.5f64;
            if lumos < 400.0f64 {
                lumos = 400.0f64;
            }
            MaxN = ((TZ - CGlobals::system_charge)
                / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                + lumos as ::core::ffi::c_int as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            if TNum_LNOs < MaxN {
                MaxN = TNum_LNOs;
            }
        }
    }
    if numprocs1 <= MaxN {
        'port_c_scope_16903: {
            av_num = MaxN as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            'port_c_scope_16971: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_16993: {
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
        'port_c_scope_16904: {
            'port_c_scope_16905: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_16939: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_16906: {
                ID = MaxN;
                while ID < numprocs1 {
                    'port_c_scope_16910: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_10872: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_16877: {
                *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_10873: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows {
            'port_c_scope_16763: {
                ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                    + i % CGlobals::nblk
                    + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows * CGlobals::nblk
                    + 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_16766: {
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
    'port_c_scope_10874: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_16636: {
                IDS = (myid1 + ID) % numprocs1;
                IDR = (myid1 - ID + numprocs1) % numprocs1;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_16641: {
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
                    'port_c_scope_16642: {
                        *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                    }
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
    Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
    'port_c_scope_10877: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_16580: {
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
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_16318: {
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
    'port_c_scope_10888: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_16278: {
                'port_c_scope_16279: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= TNum_LNOs {
                        'port_c_scope_16283: {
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
        'port_c_scope_10891: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                'port_c_scope_16249: {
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
            &raw mut TNum_LNOs,
            &raw mut TNum_LNOs,
            &raw mut TNum_LNOs,
            &raw mut alpha,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
            *Ss_LNO.offset(spin as isize),
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            &raw mut beta,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        );
        'port_c_scope_10894: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows * CGlobals::na_cols {
                'port_c_scope_16171: {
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
            &raw mut TNum_LNOs,
            &raw mut TNum_LNOs,
            &raw mut TNum_LNOs,
            &raw mut alpha,
            *Ss_LNO.offset(spin as isize),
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
            'port_c_scope_15923: {
                solve_evp_real_(
                    &raw mut TNum_LNOs,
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
            'port_c_scope_15926: {
                let mut mpiworld: ::core::ffi::c_int = 0;
                mpiworld = MPI_Comm_c2f(*MPI_CommWD1.offset(myworld1 as isize));
                elpa_solve_evp_real_2stage_double_impl_(
                    &raw mut TNum_LNOs,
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
        'port_c_scope_10908: {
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
            &raw mut TNum_LNOs,
            &raw mut TNum_LNOs,
            &raw mut TNum_LNOs,
            &raw mut alpha,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
            *Ss_LNO.offset(spin as isize),
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            &raw mut beta,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        );
        'port_c_scope_10911: {
            ID = 0 as ::core::ffi::c_int;
            while ID < numprocs1 {
                'port_c_scope_15096: {
                    IDS = (myid1 + ID) % numprocs1;
                    IDR = (myid1 - ID + numprocs1) % numprocs1;
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_15100: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows {
                            'port_c_scope_15563: {
                                ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                                    + i % CGlobals::nblk
                                    + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows
                                        * CGlobals::nblk
                                    + 1 as ::core::ffi::c_int;
                                if *is2.offset(IDS as isize) <= ig
                                    && ig <= *ie2.offset(IDS as isize)
                                {
                                    'port_c_scope_15567: {
                                        'port_c_scope_15568: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_15572: {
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
                        'port_c_scope_15194: {
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_15517: {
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
                                'port_c_scope_15477: {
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
                                'port_c_scope_15460: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_15420: {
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
                                'port_c_scope_15379: {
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
                                'port_c_scope_15362: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_15322: {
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
                                'port_c_scope_15282: {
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
                                'port_c_scope_15263: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_15195: {
                            'port_c_scope_15196: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *Num_Snd_EV.offset(IDS as isize) {
                                    'port_c_scope_15200: {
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
                    'port_c_scope_15102: {
                        k = 0 as ::core::ffi::c_int;
                        while k < *Num_Rcv_EV.offset(IDR as isize) {
                            'port_c_scope_15106: {
                                ig = *index_Rcv_i.offset(k as isize);
                                jg = *index_Rcv_j.offset(k as isize);
                                m = (jg - 1 as ::core::ffi::c_int)
                                    * (*ie2.offset(myid1 as isize) - *is2.offset(myid1 as isize)
                                        + 1 as ::core::ffi::c_int)
                                    + ig
                                    - *is2.offset(myid1 as isize);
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
        if !(SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
        Hamiltonian_Cluster_Hs(*nh.offset(spin as isize), Hs, MP, spin, spin);
    }
    'port_c_scope_10915: {
        sp = 0 as ::core::ffi::c_int;
        while sp <= SpinP_switch {
            'port_c_scope_14983: {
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
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11075: {
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_14895: {
                    'port_c_scope_14896: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= MaxN {
                            'port_c_scope_14900: {
                                if SpinP_switch == 0 as ::core::ffi::c_int {
                                    printf(
                                        b"  Eigenvalues of Kohn-Sham %2d %15.12f %15.12f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        i1,
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                    );
                                } else {
                                    printf(
                                        b"  Eigenvalues of Kohn-Sham %2d %15.12f %15.12f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        i1,
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                        *(*ko.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                    );
                                }
                            }
                            i1 += 1;
                        }
                    }
                }
            }
            let mut Beta_trial1: ::core::ffi::c_double = 0.;
            Beta_trial1 = 1.0f64 / kB / (1200.0f64 / eV2Hartree);
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 30.0f64;
            ChemP_MIN = -30.0f64;
            loop {
                'port_c_scope_14670: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    Num_State = 0.0f64;
                    'port_c_scope_14682: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_14751: {
                                'port_c_scope_14752: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= MaxN {
                                        'port_c_scope_14756: {
                                            x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                                - CGlobals::ChemP)
                                                * Beta_trial1;
                                            if x <= -max_x {
                                                x = -max_x;
                                            }
                                            if max_x <= x {
                                                x = max_x;
                                            }
                                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                                            Num_State = Num_State + spin_degeneracy * FermiF;
                                            if 0.5f64 < FermiF {
                                                CGlobals::Cluster_HOMO[spin as usize] = i1;
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            spin += 1;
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
                    if myid1 == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_14691: {
                            printf(
                                b"ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                                TZ,
                                Num_State,
                            );
                        }
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 30.0f64;
            ChemP_MIN = -30.0f64;
            loop {
                'port_c_scope_14444: {
                    if loopN != 0 as ::core::ffi::c_int {
                        'port_c_scope_14642: {
                            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                        }
                    }
                    Num_State = 0.0f64;
                    'port_c_scope_14457: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_14533: {
                                'port_c_scope_14534: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= MaxN {
                                        'port_c_scope_14538: {
                                            x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                                - CGlobals::ChemP)
                                                * CGlobals::Beta;
                                            if x <= -max_x {
                                                x = -max_x;
                                            }
                                            if max_x <= x {
                                                x = max_x;
                                            }
                                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                                            Num_State = Num_State + spin_degeneracy * FermiF;
                                            if 0.5f64 < FermiF {
                                                CGlobals::Cluster_HOMO[spin as usize] = i1;
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            spin += 1;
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
                    if myid1 == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_14466: {
                            printf(
                                b"ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                                TZ,
                                Num_State,
                            );
                        }
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_14431: {
                    printf(
                        b"  ChemP=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::ChemP,
                    );
                }
            }
            *Eele0.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            *Eele0.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
            'port_c_scope_11107: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_14264: {
                        'port_c_scope_14265: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= MaxN {
                                'port_c_scope_14269: {
                                    if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                                        x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                            - CGlobals::ChemP_XANES[spin as usize])
                                            * CGlobals::Beta;
                                    } else {
                                        x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                            - CGlobals::ChemP)
                                            * CGlobals::Beta;
                                    }
                                    if x <= -max_x {
                                        x = -max_x;
                                    }
                                    if max_x <= x {
                                        x = max_x;
                                    }
                                    FermiF = port_FermiFunc_scalar(x, spin, i1, &raw mut po, &raw mut x);
                                    *Eele0.offset(spin as isize) +=
                                        *(*ko.offset(spin as isize)).offset(i1 as isize) * FermiF;
                                }
                                i1 += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_14246: {
                    *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                        *Eele0.offset(0 as ::core::ffi::c_int as isize);
                }
            }
            time6 += Calc_DM_Cluster_collinear_LNO(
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
                TNum_LNOs,
                MPI_CommWD1,
                Comm_World_StartID1,
                CDM,
                EDM,
                ko,
                CDM1,
                EDM1,
                PDM1,
                Work1,
                EVec1,
                SP_NZeros,
                SP_Atoms,
            );
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_11112: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_11269: {
                        'port_c_scope_11270: {
                            MA_AN = 1 as ::core::ffi::c_int;
                            while MA_AN <= CGlobals::Matomnum {
                                'port_c_scope_11274: {
                                    GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_11278: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_11282: {
                                                wanB = *CGlobals::WhatSpecies.offset(
                                                    *(*CGlobals::natn.offset(GA_AN as isize))
                                                        .offset(j as isize)
                                                        as isize,
                                                );
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_11285: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < tnoA {
                                                        'port_c_scope_11289: {
                                                            'port_c_scope_11290: {
                                                                l = 0 as ::core::ffi::c_int;
                                                                while l < tnoB {
                                                                    'port_c_scope_11294: {
                                                                        My_Eele1[spin as usize]
                                                                            += *(*(*(*(*CDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*nh.offset(spin as isize)).offset(MA_AN as isize))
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
                                            j += 1;
                                        }
                                    }
                                }
                                MA_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            'port_c_scope_11113: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_11214: {
                        MPI_Allreduce(
                            (&raw mut My_Eele1 as *mut ::core::ffi::c_double).offset(spin as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            Eele1.offset(spin as isize) as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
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
            if SpinP_switch == 0 as ::core::ffi::c_int {
                *Eele1.offset(1 as ::core::ffi::c_int as isize) =
                    *Eele1.offset(0 as ::core::ffi::c_int as isize);
            }
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
                'port_c_scope_11153: {
                    printf(
                        b"Eele0[0]=%15.12f Eele0[1]=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                        *Eele0.offset(1 as ::core::ffi::c_int as isize),
                    );
                    printf(
                        b"Eele1[0]=%15.12f Eele1[1]=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                        *Eele1.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    } else if strcasecmp(mode, b"diag\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11078: {}
    }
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Calc_DM_Cluster_collinear_LNO(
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
    mut TNum_LNOs: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut DM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut PDM1: *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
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
    let mut tnoA0: ::core::ffi::c_int = 0;
    let mut tnoB0: ::core::ffi::c_int = 0;
    let mut MB_AN: ::core::ffi::c_int = 0;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut FermiF2: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut diffF: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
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
    let mut FF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dFF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut CDM_LNO: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EDM_LNO: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Mat1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Mat2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TmpEVec0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TmpEVec1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    dtime(&raw mut stime);
    kmin = *is2.offset(myid1 as isize);
    kmax = *ie2.offset(myid1 as isize);
    FF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((TNum_LNOs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    dFF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((TNum_LNOs + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    TmpEVec0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11560: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_14139: {
                let fresh0 = &raw mut *TmpEVec0.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((kmax - kmin + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    TmpEVec1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11562: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_14088: {
                let fresh1 = &raw mut *TmpEVec1.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((kmax - kmin + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CDM_LNO = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    EDM_LNO = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Mat1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Mat2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    spin = myworld1;
    loop {
        'port_c_scope_12760: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                'port_c_scope_12764: {
                    *DM1.offset(i as isize) = 0.0f64;
                    *EDM1.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        po = 0 as ::core::ffi::c_int;
        'port_c_scope_11570: {
            k = *is2.offset(myid1 as isize);
            while k <= *ie2.offset(myid1 as isize) {
                'port_c_scope_13892: {
                    x = (*(*ko.offset(spin as isize)).offset(k as isize) - CGlobals::ChemP)
                        * CGlobals::Beta;
                    if x <= -max_x {
                        x = -max_x;
                    }
                    if max_x <= x {
                        x = max_x;
                    }
                    FermiF = port_FermiFunc_scalar(x, spin, k, &raw mut po, &raw mut x);
                    *FF.offset(k as isize) = FermiF;
                }
                k += 1;
            }
        }
        p = 0 as ::core::ffi::c_int;
        'port_c_scope_11572: {
            GA_AN = 1 as ::core::ffi::c_int;
            while GA_AN <= CGlobals::atomnum {
                'port_c_scope_13483: {
                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                    tnoA = *CGlobals::LNOs_Num_predefined.offset(wanA as isize);
                    Anum = *MP.offset(GA_AN as isize);
                    'port_c_scope_13487: {
                        i = 0 as ::core::ffi::c_int;
                        while i < tnoA {
                            'port_c_scope_13768: {
                                i0 = (Anum + i - 1 as ::core::ffi::c_int)
                                    * (*ie2.offset(myid1 as isize) - *is2.offset(myid1 as isize)
                                        + 1 as ::core::ffi::c_int)
                                    - *is2.offset(myid1 as isize);
                                'port_c_scope_13770: {
                                    k = kmin;
                                    while k <= kmax {
                                        'port_c_scope_13774: {
                                            *(*TmpEVec0.offset(i as isize))
                                                .offset((k - kmin) as isize) = *(*EVec1
                                                .offset(spin as isize))
                                            .offset((i0 + k) as isize);
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_13488: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                            'port_c_scope_13492: {
                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                    .offset(LB_AN as isize);
                                wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                tnoB = *CGlobals::LNOs_Num_predefined.offset(wanB as isize);
                                Bnum = *MP.offset(GB_AN as isize);
                                'port_c_scope_13497: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < tnoB {
                                        'port_c_scope_13631: {
                                            j0 = (Bnum + j - 1 as ::core::ffi::c_int)
                                                * (*ie2.offset(myid1 as isize)
                                                    - *is2.offset(myid1 as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                - *is2.offset(myid1 as isize);
                                            'port_c_scope_13633: {
                                                k = kmin;
                                                while k <= kmax {
                                                    'port_c_scope_13637: {
                                                        *(*TmpEVec1.offset(j as isize))
                                                            .offset((k - kmin) as isize) =
                                                            *(*EVec1.offset(spin as isize))
                                                                .offset((j0 + k) as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                                'port_c_scope_13498: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tnoA {
                                        'port_c_scope_13502: {
                                            'port_c_scope_13503: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < tnoB {
                                                    'port_c_scope_13507: {
                                                        sum1 = 0.0f64;
                                                        sum2 = 0.0f64;
                                                        'port_c_scope_13510: {
                                                            k = kmin;
                                                            while k <= kmax {
                                                                'port_c_scope_13535: {
                                                                    dum = *FF.offset(k as isize)
                                                                        * *(*TmpEVec0
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            (k - kmin) as isize,
                                                                        )
                                                                        * *(*TmpEVec1
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            (k - kmin) as isize,
                                                                        );
                                                                    sum1 += dum;
                                                                    sum2 += dum
                                                                        * *(*ko
                                                                            .offset(spin as isize))
                                                                        .offset(k as isize);
                                                                }
                                                                k += 1;
                                                            }
                                                        }
                                                        *DM1.offset(p as isize) = sum1;
                                                        *EDM1.offset(p as isize) = sum2;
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
        MPI_Allreduce(
            DM1 as *const ::core::ffi::c_void,
            Work1 as *mut ::core::ffi::c_void,
            size_H1,
            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
            *MPI_CommWD1.offset(myworld1 as isize),
        );
        'port_c_scope_11574: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                *DM1.offset(i as isize) = *Work1.offset(i as isize);
                i += 1;
            }
        }
        MPI_Allreduce(
            EDM1 as *const ::core::ffi::c_void,
            Work1 as *mut ::core::ffi::c_void,
            size_H1,
            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
            *MPI_CommWD1.offset(myworld1 as isize),
        );
        'port_c_scope_11576: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                *EDM1.offset(i as isize) = *Work1.offset(i as isize);
                i += 1;
            }
        }
        p = 0 as ::core::ffi::c_int;
        'port_c_scope_11578: {
            GA_AN = 1 as ::core::ffi::c_int;
            while GA_AN <= CGlobals::atomnum {
                'port_c_scope_12807: {
                    MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                    tnoA0 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    tnoA = *CGlobals::LNOs_Num_predefined.offset(wanA as isize);
                    Anum = *MP.offset(GA_AN as isize);
                    ID = *CGlobals::G2ID.offset(GA_AN as isize);
                    'port_c_scope_12814: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                            'port_c_scope_12818: {
                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                    .offset(LB_AN as isize);
                                MB_AN = *CGlobals::S_G2M.offset(GB_AN as isize);
                                wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                tnoB0 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                tnoB = *CGlobals::LNOs_Num_predefined.offset(wanB as isize);
                                Bnum = *MP.offset(GB_AN as isize);
                                if myid0 == ID {
                                    'port_c_scope_12827: {
                                        'port_c_scope_12858: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_13180: {
                                                    'port_c_scope_13181: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_13185: {
                                                                *CDM_LNO.offset(
                                                                    (i * tnoB + j) as isize,
                                                                ) = *DM1.offset(p as isize);
                                                                *EDM_LNO.offset(
                                                                    (i * tnoB + j) as isize,
                                                                ) = *EDM1.offset(p as isize);
                                                                p += 1;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_12859: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA0 {
                                                'port_c_scope_13032: {
                                                    'port_c_scope_13033: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_13037: {
                                                                sum1 = 0.0f64;
                                                                sum2 = 0.0f64;
                                                                'port_c_scope_13040: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k < tnoA {
                                                                        'port_c_scope_13074: {
                                                                            sum1 += *(*(*CGlobals::LNO_coes
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(
                                                                                (tnoA0 * k + i)
                                                                                    as isize,
                                                                            )
                                                                                * *CDM_LNO.offset(
                                                                                    (k * tnoB + j)
                                                                                        as isize,
                                                                                );
                                                                            sum2 += *(*(*CGlobals::LNO_coes
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(
                                                                                (tnoA0 * k + i)
                                                                                    as isize,
                                                                            )
                                                                                * *EDM_LNO.offset(
                                                                                    (k * tnoB + j)
                                                                                        as isize,
                                                                                );
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                                *Mat1.offset(
                                                                    (i * tnoB + j) as isize,
                                                                ) = sum1;
                                                                *Mat2.offset(
                                                                    (i * tnoB + j) as isize,
                                                                ) = sum2;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_12860: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA0 {
                                                'port_c_scope_12864: {
                                                    'port_c_scope_12865: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB0 {
                                                            'port_c_scope_12869: {
                                                                sum1 = 0.0f64;
                                                                sum2 = 0.0f64;
                                                                'port_c_scope_12872: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k < tnoB {
                                                                        'port_c_scope_12926: {
                                                                            sum1 += *Mat1.offset(
                                                                                (i * tnoB + k)
                                                                                    as isize,
                                                                            )
                                                                                * *(*(*CGlobals::LNO_coes
                                                                                    .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                                .offset(
                                                                                    MB_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (tnoB0 * k + j)
                                                                                        as isize,
                                                                                );
                                                                            sum2 += *Mat2.offset(
                                                                                (i * tnoB + k)
                                                                                    as isize,
                                                                            )
                                                                                * *(*(*CGlobals::LNO_coes
                                                                                    .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                                .offset(
                                                                                    MB_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (tnoB0 * k + j)
                                                                                        as isize,
                                                                                );
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = sum1;
                                                                *(*(*(*(*EDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = sum2;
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
                                    'port_c_scope_12828: {
                                        'port_c_scope_12829: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_12833: {
                                                    'port_c_scope_12834: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_12838: {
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
        if !(CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
    }
    if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 != 1 as ::core::ffi::c_int {
        'port_c_scope_11718: {
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12716: {
                    MPI_Isend(
                        DM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12681: {
                    MPI_Isend(
                        DM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12638: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12595: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            MPI_Bcast(
                Work1 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            'port_c_scope_11724: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    *DM1.offset(i as isize) = *Work1.offset(i as isize);
                    i += 1;
                }
            }
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12514: {
                    MPI_Isend(
                        EDM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12478: {
                    MPI_Isend(
                        EDM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12435: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_12388: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            MPI_Bcast(
                Work1 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            'port_c_scope_11730: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    *EDM1.offset(i as isize) = *Work1.offset(i as isize);
                    i += 1;
                }
            }
            if myworld1 == 0 as ::core::ffi::c_int {
                spin = 1 as ::core::ffi::c_int;
            } else if myworld1 == 1 as ::core::ffi::c_int {
                spin = 0 as ::core::ffi::c_int;
            }
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_11733: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_11737: {
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA0 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        tnoA = *CGlobals::LNOs_Num_predefined.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        ID = *CGlobals::G2ID.offset(GA_AN as isize);
                        'port_c_scope_11744: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_11748: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    MB_AN = *CGlobals::S_G2M.offset(GB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB0 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    tnoB = *CGlobals::LNOs_Num_predefined.offset(wanB as isize);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    if myid0 == ID {
                                        'port_c_scope_12087: {
                                            'port_c_scope_12119: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_12123: {
                                                        'port_c_scope_12124: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_12128: {
                                                                    *CDM_LNO.offset(
                                                                        (i * tnoB + j) as isize,
                                                                    ) = *DM1.offset(p as isize);
                                                                    *EDM_LNO.offset(
                                                                        (i * tnoB + j) as isize,
                                                                    ) = *EDM1.offset(p as isize);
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
                                        'port_c_scope_12088: {
                                            'port_c_scope_12089: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_12093: {
                                                        'port_c_scope_12094: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_12098: {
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
                                    'port_c_scope_11756: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA0 {
                                            'port_c_scope_11940: {
                                                'port_c_scope_11941: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_11945: {
                                                            sum1 = 0.0f64;
                                                            sum2 = 0.0f64;
                                                            'port_c_scope_11948: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < tnoA {
                                                                    'port_c_scope_11982: {
                                                                        sum1 += *(*(*CGlobals::LNO_coes
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(MA_AN as isize))
                                                                        .offset(
                                                                            (tnoA0 * k + i)
                                                                                as isize,
                                                                        ) * *CDM_LNO
                                                                            .offset(
                                                                                (k * tnoB + j)
                                                                                    as isize,
                                                                            );
                                                                        sum2 += *(*(*CGlobals::LNO_coes
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(MA_AN as isize))
                                                                        .offset(
                                                                            (tnoA0 * k + i)
                                                                                as isize,
                                                                        ) * *EDM_LNO
                                                                            .offset(
                                                                                (k * tnoB + j)
                                                                                    as isize,
                                                                            );
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            *Mat1.offset((i * tnoB + j) as isize) =
                                                                sum1;
                                                            *Mat2.offset((i * tnoB + j) as isize) =
                                                                sum2;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    'port_c_scope_11757: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA0 {
                                            'port_c_scope_11761: {
                                                'port_c_scope_11762: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB0 {
                                                        'port_c_scope_11766: {
                                                            sum1 = 0.0f64;
                                                            sum2 = 0.0f64;
                                                            'port_c_scope_11769: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < tnoB {
                                                                    'port_c_scope_11829: {
                                                                        sum1 += *Mat1.offset(
                                                                            (i * tnoB + k) as isize,
                                                                        ) * *(*(*CGlobals::LNO_coes
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(MB_AN as isize))
                                                                        .offset(
                                                                            (tnoB0 * k + j)
                                                                                as isize,
                                                                        );
                                                                        sum2 += *Mat2.offset(
                                                                            (i * tnoB + k) as isize,
                                                                        ) * *(*(*CGlobals::LNO_coes
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(MB_AN as isize))
                                                                        .offset(
                                                                            (tnoB0 * k + j)
                                                                                as isize,
                                                                        );
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            *(*(*(*(*CDM
                                                                .offset(spin as isize))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = sum1;
                                                            *(*(*(*(*EDM
                                                                .offset(spin as isize))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = sum2;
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
    free(dFF as *mut ::core::ffi::c_void);
    free(FF as *mut ::core::ffi::c_void);
    'port_c_scope_11582: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11677: {
                free(*TmpEVec0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(TmpEVec0 as *mut ::core::ffi::c_void);
    'port_c_scope_11584: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11643: {
                free(*TmpEVec1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(TmpEVec1 as *mut ::core::ffi::c_void);
    free(CDM_LNO as *mut ::core::ffi::c_void);
    free(EDM_LNO as *mut ::core::ffi::c_void);
    free(Mat1 as *mut ::core::ffi::c_void);
    free(Mat2 as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Lapack_LU_Dinverse(
    mut n: ::core::ffi::c_int,
    mut A: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut thisprogram: *mut ::core::ffi::c_char = b"Lapack_LU_inverse\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut det: ::core::ffi::c_double = 0.;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    ipiv =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n as size_t))
            as *mut ::core::ffi::c_int;
    dgetrf_(
        &raw mut n,
        &raw mut n,
        A,
        &raw mut n,
        ipiv as *mut INTEGER,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_21250: {
            printf(
                b"dgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
                thisprogram,
            );
        }
    }
    det = 1.0f64;
    'port_c_scope_21093: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_21211: {
                tmp = det;
                det = tmp * *A.offset((n * i + i) as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_21094: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_21179: {
                if *ipiv.offset(i as isize) != i + 1 as ::core::ffi::c_int {
                    'port_c_scope_21182: {
                        det = -det;
                    }
                }
            }
            i += 1;
        }
    }
    lwork = 4 as ::core::ffi::c_int * n;
    work = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(lwork as size_t),
    ) as *mut ::core::ffi::c_double;
    dgetri_(
        &raw mut n,
        A,
        &raw mut n,
        ipiv as *mut INTEGER,
        work,
        &raw mut lwork,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_21120: {
            printf(
                b"dgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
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
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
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
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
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
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut system_charge: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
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
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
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
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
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
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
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
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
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
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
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
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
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
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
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
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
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
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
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
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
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
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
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
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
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
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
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
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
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
