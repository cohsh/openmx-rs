// Original source: source/Band_DFT_NonCol.c.
// /**********************************************************************
//   Band_DFT_NonCol.c:
//
//      Band_DFT_NonCol.c is a subroutine to perform band calculations
//      based on a non-collinear DFT.
//
//   Log of Band_DFT_NonCol.c:
//
//      16/Feb./2019  Released by T. Ozaki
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
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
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
    fn Hamiltonian_Band_NC_Hs2(
        Hs11: *mut dcomplex,
        Hs22: *mut dcomplex,
        Hs12: *mut dcomplex,
        Hs2: *mut dcomplex,
        mpi_commWD: MPI_Comm,
    );
    fn Overlap_Band_NC_Ss2(Ss: *mut dcomplex, Ss2: *mut dcomplex, mpi_commWD: MPI_Comm);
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
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    fn FermiFunc_NC(x: ::core::ffi::c_double, orb: ::core::ffi::c_int) -> ::core::ffi::c_double;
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
    fn Cblacs_barrier(_: ::core::ffi::c_int, _: *mut ::core::ffi::c_char);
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Shift_K_Point: ::core::ffi::c_double = 1.0e-12f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Band_DFT_NonCol(
    mut mode: *mut ::core::ffi::c_char,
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
    mut Hs11: *mut dcomplex,
    mut Hs22: *mut dcomplex,
    mut Hs12: *mut dcomplex,
    mut EVec1: *mut *mut dcomplex,
    mut Ss: *mut dcomplex,
    mut Cs: *mut dcomplex,
    mut Hs: *mut dcomplex,
    mut Ss2: *mut dcomplex,
    mut Cs2: *mut dcomplex,
    mut Hs2: *mut dcomplex,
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
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut lmax: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut s1: ::core::ffi::c_int = 0;
    let mut e1: ::core::ffi::c_int = 0;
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
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut sum_weights: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut eig: ::core::ffi::c_double = 0.;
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
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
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
    let mut x_cut: ::core::ffi::c_double = 60.0f64;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut file_EV: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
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
    let mut time13: ::core::ffi::c_double = 0.;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut file: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut BUF: [*mut ::core::ffi::c_char; 1000] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 1000];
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
    let mut rDM11: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut rDM22: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut rDM12: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iDM12: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iDM11: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iDM22: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut rEDM11: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut rEDM22: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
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
    time13 = 0.0f64;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    Num_Comm_World1 = 1 as ::core::ffi::c_int;
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11078: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_30629: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = n * 2 as ::core::ffi::c_int;
    TZ = 0.0f64;
    'port_c_scope_11081: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_30589: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    lumos = (TZ - CGlobals::system_charge) * 0.200f64;
    if lumos < 60.0f64 {
        lumos = 200.0f64;
    }
    MaxN = (TZ - CGlobals::system_charge + lumos as ::core::ffi::c_int as ::core::ffi::c_double)
        as ::core::ffi::c_int;
    if n2 < MaxN {
        MaxN = n2;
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
    CGlobals::ReEVec_i1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11090: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30464: {
                let fresh0 = &raw mut *CGlobals::ReEVec_i1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::ImEVec_i1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11092: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30416: {
                let fresh1 = &raw mut *CGlobals::ImEVec_i1.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::ReEVec_i2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11094: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30368: {
                let fresh2 = &raw mut *CGlobals::ReEVec_i2.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::ImEVec_i2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11096: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30320: {
                let fresh3 = &raw mut *CGlobals::ImEVec_i2.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::ReEVec_j1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11098: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30272: {
                let fresh4 = &raw mut *CGlobals::ReEVec_j1.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::ImEVec_j1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11100: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30224: {
                let fresh5 = &raw mut *CGlobals::ImEVec_j1.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::ReEVec_j2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11102: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30176: {
                let fresh6 = &raw mut *CGlobals::ReEVec_j2.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::ImEVec_j2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11104: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_30128: {
                let fresh7 = &raw mut *CGlobals::ImEVec_j2.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    size_H1 = Get_OneD_HS_Col(
        0 as ::core::ffi::c_int,
        *nh.offset(0 as ::core::ffi::c_int as isize),
        &raw mut tmp,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    rDM11 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    rDM22 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    rDM12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    iDM11 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    iDM22 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    iDM12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    rEDM11 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    rEDM22 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_11114: {
        i = 0 as ::core::ffi::c_int;
        while i < size_H1 {
            'port_c_scope_29940: {
                *rDM11.offset(i as isize) = 0.0f64;
                *rDM22.offset(i as isize) = 0.0f64;
                *rDM12.offset(i as isize) = 0.0f64;
                *iDM11.offset(i as isize) = 0.0f64;
                *iDM22.offset(i as isize) = 0.0f64;
                *iDM12.offset(i as isize) = 0.0f64;
                *rEDM11.offset(i as isize) = 0.0f64;
                *rEDM22.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_11115: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_29573: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_29578: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_29582: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_29587: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_29591: {
                                        'port_c_scope_29592: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_29596: {
                                                    *(*(*(*(*CDM.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*CDM.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*CDM.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*CDM.offset(
                                                        3 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*EDM.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*EDM.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*EDM.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*EDM.offset(
                                                        3 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*(*CGlobals::iDM.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = 0.0f64;
                                                    *(*(*(*(*(*CGlobals::iDM.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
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
                        LB_AN += 1;
                    }
                }
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_11116: {
        i = 0 as ::core::ffi::c_int;
        while i < knum_i {
            'port_c_scope_29519: {
                'port_c_scope_29520: {
                    j = 0 as ::core::ffi::c_int;
                    while j < knum_j {
                        'port_c_scope_29524: {
                            'port_c_scope_29525: {
                                k = 0 as ::core::ffi::c_int;
                                while k < knum_k {
                                    'port_c_scope_29529: {
                                        *(*(*k_op.offset(i as isize)).offset(j as isize))
                                            .offset(k as isize) = 1 as ::core::ffi::c_int;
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
    'port_c_scope_11118: {
        i = 0 as ::core::ffi::c_int;
        while i < knum_i {
            'port_c_scope_29457: {
                'port_c_scope_29458: {
                    j = 0 as ::core::ffi::c_int;
                    while j < knum_j {
                        'port_c_scope_29462: {
                            'port_c_scope_29463: {
                                k = 0 as ::core::ffi::c_int;
                                while k < knum_k {
                                    'port_c_scope_29467: {
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                        {
                                            'port_c_scope_29470: {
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
        'port_c_scope_28539: {
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_28974: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_29246: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = -0.5f64
                                + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64 * knum_i as ::core::ffi::c_double)
                                + Shift_K_Point;
                        }
                        'port_c_scope_29248: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_29252: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = -0.5f64
                                            + (2.0f64 * j as ::core::ffi::c_double + 1.0f64)
                                                / (2.0f64 * knum_j as ::core::ffi::c_double)
                                            - Shift_K_Point;
                                    }
                                    'port_c_scope_29254: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_29258: {
                                                if knum_k == 1 as ::core::ffi::c_int {
                                                    k3 = 0.0f64;
                                                } else {
                                                    k3 = -0.5f64
                                                        + (2.0f64 * k as ::core::ffi::c_double
                                                            + 1.0f64)
                                                            / (2.0f64
                                                                * knum_k as ::core::ffi::c_double)
                                                        + 2.0f64 * Shift_K_Point;
                                                }
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_29262: {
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
                'port_c_scope_28977: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_28980: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_29168: {
                                if knum_i == 1 as ::core::ffi::c_int {
                                    k1 = 0.0f64;
                                } else {
                                    k1 = -0.5f64
                                        + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64 * knum_i as ::core::ffi::c_double)
                                        + Shift_K_Point;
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
                    'port_c_scope_28985: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_29088: {
                                if knum_j == 1 as ::core::ffi::c_int {
                                    k2 = 0.0f64;
                                } else {
                                    k2 = -0.5f64
                                        + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64 * knum_j as ::core::ffi::c_double)
                                        - Shift_K_Point;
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
                    'port_c_scope_28990: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_29006: {
                                if knum_k == 1 as ::core::ffi::c_int {
                                    k3 = 0.0f64;
                                } else {
                                    k3 = -0.5f64
                                        + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                            / (2.0f64 * knum_k as ::core::ffi::c_double)
                                        + 2.0f64 * Shift_K_Point;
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
    } else if CGlobals::way_of_kpoint == 3 as ::core::ffi::c_int {
        'port_c_scope_28542: {
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_28544: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_28792: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = i as ::core::ffi::c_double / knum_i as ::core::ffi::c_double
                                + Shift_K_Point;
                        }
                        'port_c_scope_28794: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_28798: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = j as ::core::ffi::c_double
                                            / knum_j as ::core::ffi::c_double
                                            - Shift_K_Point;
                                    }
                                    'port_c_scope_28800: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_28804: {
                                                if knum_k == 1 as ::core::ffi::c_int {
                                                    k3 = 0.0f64;
                                                } else {
                                                    k3 = k as ::core::ffi::c_double
                                                        / knum_k as ::core::ffi::c_double
                                                        + 2.0f64 * Shift_K_Point;
                                                }
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_28808: {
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
                'port_c_scope_28547: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_28550: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_28723: {
                                if knum_i == 1 as ::core::ffi::c_int {
                                    k1 = 0.0f64;
                                } else {
                                    k1 = i as ::core::ffi::c_double
                                        / knum_i as ::core::ffi::c_double
                                        + Shift_K_Point;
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
                    'port_c_scope_28555: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_28652: {
                                if knum_j == 1 as ::core::ffi::c_int {
                                    k2 = 0.0f64;
                                } else {
                                    k2 = i as ::core::ffi::c_double
                                        / knum_j as ::core::ffi::c_double
                                        - Shift_K_Point;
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
                    'port_c_scope_28560: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_28576: {
                                if knum_k == 1 as ::core::ffi::c_int {
                                    k3 = 0.0f64;
                                } else {
                                    k3 = i as ::core::ffi::c_double
                                        / knum_k as ::core::ffi::c_double
                                        + 2.0f64 * Shift_K_Point;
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
    'port_c_scope_11121: {
        k = 0 as ::core::ffi::c_int;
        while k < T_knum {
            'port_c_scope_28516: {
                sum_weights += *T_k_op.offset(k as isize) as ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    if numprocs1 < T_knum {
        'port_c_scope_28215: {
            parallel_mode = 0 as ::core::ffi::c_int;
            'port_c_scope_28292: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_28402: {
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
                        'port_c_scope_28408: {
                            k = S_knum;
                            while k <= E_knum {
                                'port_c_scope_28412: {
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
        'port_c_scope_28216: {
            parallel_mode = 1 as ::core::ffi::c_int;
            num_kloop0 = 1 as ::core::ffi::c_int;
            Num_Comm_World2 = T_knum;
            MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
            S_knum = myworld2;
            'port_c_scope_28223: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_28227: {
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
        &raw mut all_knum as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_prod as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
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
        'port_c_scope_27947: {
            av_num = n as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            'port_c_scope_28015: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs2 {
                    'port_c_scope_28037: {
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
        'port_c_scope_27948: {
            'port_c_scope_27949: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_27983: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_27950: {
                ID = n;
                while ID < numprocs2 {
                    'port_c_scope_27954: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    if numprocs2 <= MaxN {
        'port_c_scope_27798: {
            av_num = MaxN as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            'port_c_scope_27866: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs2 {
                    'port_c_scope_27888: {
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
        'port_c_scope_27799: {
            'port_c_scope_27800: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_27834: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_27801: {
                ID = MaxN;
                while ID < numprocs2 {
                    'port_c_scope_27805: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_11133: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_27772: {
                *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_11134: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows2 {
            'port_c_scope_27658: {
                ig = CGlobals::np_rows2 * CGlobals::nblk2 * (i / CGlobals::nblk2)
                    + i % CGlobals::nblk2
                    + (CGlobals::np_rows2 + CGlobals::my_prow2) % CGlobals::np_rows2
                        * CGlobals::nblk2
                    + 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_27661: {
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
                    *Num_Snd_EV.offset(ID0 as isize) += CGlobals::na_cols2;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11135: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_27531: {
                IDS = (myid2 + ID) % numprocs2;
                IDR = (myid2 - ID + numprocs2) % numprocs2;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_27536: {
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
                    'port_c_scope_27537: {
                        *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                    }
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
    Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
    'port_c_scope_11138: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs2 {
            'port_c_scope_27475: {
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
        'port_c_scope_26990: {
            PrintMemory(
                b"Band_DFT_NonCol: My_NZeros\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: SP_NZeros\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: SP_Atoms\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: is1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: ie1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: is2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: ie2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: Num_Rcv_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: index_Snd_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: index_Snd_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: EVec_Snd\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize)
                    .wrapping_mul(2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: index_Rcv_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: index_Rcv_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: EVec_Rcv\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize)
                    .wrapping_mul(2 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: rDM11\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: rDM22\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: rDM12\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: iDM11\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: iDM22\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: iDM12\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: rEDM11\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: rEDM22\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_H1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    dtime(&raw mut SiloopTime);
    'port_c_scope_11149: {
        kloop0 = 0 as ::core::ffi::c_int;
        while kloop0 < max_num_kloop0 {
            'port_c_scope_24485: {
                if kloop0 < num_kloop0 {
                    'port_c_scope_26936: {
                        kloop = S_knum + kloop0;
                        k1 = *T_KGrids1.offset(kloop as isize);
                        k2 = *T_KGrids2.offset(kloop as isize);
                        k3 = *T_KGrids3.offset(kloop as isize);
                    }
                }
                if SCF_iter == 1 as ::core::ffi::c_int || all_knum != 1 as ::core::ffi::c_int {
                    'port_c_scope_26460: {
                        'port_c_scope_26461: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                'port_c_scope_26896: {
                                    *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                }
                                i += 1;
                            }
                        }
                        Construct_Band_Ms(0 as ::core::ffi::c_int, CntOLP, H1, Cs, MP, k1, k2, k3);
                        if kloop0 < num_kloop0 {
                            'port_c_scope_26465: {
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
                                if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int
                                    || numprocs2 < 5 as ::core::ffi::c_int
                                {
                                    'port_c_scope_26740: {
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
                                    'port_c_scope_26743: {
                                        let mut mpiworld: ::core::ffi::c_int = 0;
                                        mpiworld =
                                            MPI_Comm_c2f(*MPI_CommWD2.offset(myworld2 as isize));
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
                                    'port_c_scope_26670: {
                                        printf(
                                            b" myid0=%2d kloop %2d  k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            myid0,
                                            kloop,
                                            *T_KGrids1.offset(kloop as isize),
                                            *T_KGrids2.offset(kloop as isize),
                                            *T_KGrids3.offset(kloop as isize),
                                        );
                                        'port_c_scope_26672: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= n {
                                                'port_c_scope_26676: {
                                                    printf(
                                                        b"  Eigenvalues of OLP  %2d  %15.12f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        i,
                                                        *ko.offset(i as isize),
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_26474: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= n {
                                        'port_c_scope_26625: {
                                            if *ko.offset(l as isize) < 1.0e-10f64 {
                                                *ko.offset(l as isize) = 1.0e-10f64;
                                            }
                                            *ko.offset(l as isize) =
                                                1.0f64 / sqrt(*ko.offset(l as isize));
                                        }
                                        l += 1;
                                    }
                                }
                                'port_c_scope_26475: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows {
                                        'port_c_scope_26493: {
                                            'port_c_scope_26494: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::na_cols {
                                                    'port_c_scope_26498: {
                                                        jg = CGlobals::np_cols
                                                            * CGlobals::nblk
                                                            * (j / CGlobals::nblk)
                                                            + j % CGlobals::nblk
                                                            + (CGlobals::np_cols
                                                                + CGlobals::my_pcol)
                                                                % CGlobals::np_cols
                                                                * CGlobals::nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .r = (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .r * *ko.offset(jg as isize);
                                                        (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .i = (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .i * *ko.offset(jg as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                Overlap_Band_NC_Ss2(
                                    Ss,
                                    Ss2,
                                    *MPI_CommWD2.offset(myworld2 as isize),
                                );
                            }
                        }
                    }
                }
                'port_c_scope_24491: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_26388: {
                            *Hs11.offset(i as isize) = Complex(0.0f64, 0.0f64);
                            *Hs22.offset(i as isize) = Complex(0.0f64, 0.0f64);
                            *Hs12.offset(i as isize) = Complex(0.0f64, 0.0f64);
                        }
                        i += 1;
                    }
                }
                Construct_Band_Ms(
                    0 as ::core::ffi::c_int,
                    *nh.offset(0 as ::core::ffi::c_int as isize),
                    H1,
                    Hs11,
                    MP,
                    k1,
                    k2,
                    k3,
                );
                Construct_Band_Ms(
                    0 as ::core::ffi::c_int,
                    *nh.offset(1 as ::core::ffi::c_int as isize),
                    H1,
                    Hs22,
                    MP,
                    k1,
                    k2,
                    k3,
                );
                Construct_Band_Ms(
                    0 as ::core::ffi::c_int,
                    *nh.offset(2 as ::core::ffi::c_int as isize),
                    H1,
                    Hs12,
                    MP,
                    k1,
                    k2,
                    k3,
                );
                Construct_Band_Ms(
                    1 as ::core::ffi::c_int,
                    *nh.offset(3 as ::core::ffi::c_int as isize),
                    H1,
                    Hs12,
                    MP,
                    k1,
                    k2,
                    k3,
                );
                Construct_Band_Ms(
                    1 as ::core::ffi::c_int,
                    *ImNL.offset(0 as ::core::ffi::c_int as isize),
                    H1,
                    Hs11,
                    MP,
                    k1,
                    k2,
                    k3,
                );
                Construct_Band_Ms(
                    1 as ::core::ffi::c_int,
                    *ImNL.offset(1 as ::core::ffi::c_int as isize),
                    H1,
                    Hs22,
                    MP,
                    k1,
                    k2,
                    k3,
                );
                Construct_Band_Ms(
                    1 as ::core::ffi::c_int,
                    *ImNL.offset(2 as ::core::ffi::c_int as isize),
                    H1,
                    Hs12,
                    MP,
                    k1,
                    k2,
                    k3,
                );
                if kloop0 < num_kloop0 {
                    'port_c_scope_25381: {
                        'port_c_scope_25383: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt1,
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
                            Hs11,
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
                        'port_c_scope_25386: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                *Hs11.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt1,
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
                            Hs11,
                            &raw mut ONE,
                            &raw mut ONE,
                            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                        );
                        'port_c_scope_25389: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt1,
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
                            Hs12,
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
                        'port_c_scope_25392: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                *Hs12.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt1,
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
                            Hs12,
                            &raw mut ONE,
                            &raw mut ONE,
                            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                        );
                        'port_c_scope_25395: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt1,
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
                            Hs22,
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
                        'port_c_scope_25398: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                *Hs22.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                i += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt1,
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
                            Hs22,
                            &raw mut ONE,
                            &raw mut ONE,
                            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                        );
                        Hamiltonian_Band_NC_Hs2(
                            Hs11,
                            Hs22,
                            Hs12,
                            Hs2,
                            *MPI_CommWD2.offset(myworld2 as isize),
                        );
                        MPI_Comm_split(
                            *MPI_CommWD2.offset(myworld2 as isize),
                            CGlobals::my_pcol2,
                            CGlobals::my_prow2,
                            &raw mut mpi_comm_rows,
                        );
                        MPI_Comm_split(
                            *MPI_CommWD2.offset(myworld2 as isize),
                            CGlobals::my_prow2,
                            CGlobals::my_pcol2,
                            &raw mut mpi_comm_cols,
                        );
                        mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
                        mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
                        if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int
                            || numprocs2 < 5 as ::core::ffi::c_int
                        {
                            'port_c_scope_25554: {
                                solve_evp_complex_(
                                    &raw mut n2,
                                    &raw mut MaxN,
                                    Hs2,
                                    &raw mut CGlobals::na_rows2,
                                    ko.offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    Cs2,
                                    &raw mut CGlobals::na_rows2,
                                    &raw mut CGlobals::nblk2,
                                    &raw mut mpi_comm_rows_int,
                                    &raw mut mpi_comm_cols_int,
                                );
                            }
                        } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                            'port_c_scope_25557: {
                                let mut mpiworld: ::core::ffi::c_int = 0;
                                mpiworld = MPI_Comm_c2f(*MPI_CommWD2.offset(myworld2 as isize));
                                elpa_solve_evp_complex_2stage_double_impl_(
                                    &raw mut n2,
                                    &raw mut MaxN,
                                    Hs2,
                                    &raw mut CGlobals::na_rows2,
                                    ko.offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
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
                            'port_c_scope_25512: {
                                'port_c_scope_25513: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= MaxN {
                                        'port_c_scope_25517: {
                                            printf(
                                                b"  Eigenvalues of Kohn-Sham %2d  %15.12f\n\0"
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
                        'port_c_scope_25412: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= MaxN {
                                'port_c_scope_25482: {
                                    *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(kloop as isize))
                                    .offset(l as isize) = *ko.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                        if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                            && 0 as ::core::ffi::c_int <= kloop
                        {
                            'port_c_scope_25415: {
                                printf(
                                    b" myid0=%2d  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    myid0,
                                    kloop,
                                    *T_KGrids1.offset(kloop as isize),
                                    *T_KGrids2.offset(kloop as isize),
                                    *T_KGrids3.offset(kloop as isize),
                                );
                                'port_c_scope_25417: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= n2 {
                                        'port_c_scope_25421: {
                                            printf(
                                                b"  Eigenvalues of Kohn-Sham %2d  %15.12f\n\0"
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
                    }
                }
                if all_knum == 1 as ::core::ffi::c_int {
                    'port_c_scope_24523: {
                        'port_c_scope_24524: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::na_rows2 * CGlobals::na_cols2 {
                                'port_c_scope_25324: {
                                    (*Hs2.offset(k as isize)).r = 0.0f64;
                                    (*Hs2.offset(k as isize)).i = 0.0f64;
                                }
                                k += 1;
                            }
                        }
                        Cblacs_barrier(
                            CGlobals::ictxt1_2,
                            b"A\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                        );
                        pzgemm_(
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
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
                        'port_c_scope_24527: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs2 {
                                'port_c_scope_24531: {
                                    IDS = (myid2 + ID) % numprocs2;
                                    IDR = (myid2 - ID + numprocs2) % numprocs2;
                                    k = 0 as ::core::ffi::c_int;
                                    'port_c_scope_24535: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::na_rows2 {
                                            'port_c_scope_25046: {
                                                ig = CGlobals::np_rows2
                                                    * CGlobals::nblk2
                                                    * (i / CGlobals::nblk2)
                                                    + i % CGlobals::nblk2
                                                    + (CGlobals::np_rows2 + CGlobals::my_prow2)
                                                        % CGlobals::np_rows2
                                                        * CGlobals::nblk2
                                                    + 1 as ::core::ffi::c_int;
                                                if *is2.offset(IDS as isize) <= ig
                                                    && ig <= *ie2.offset(IDS as isize)
                                                {
                                                    'port_c_scope_25050: {
                                                        'port_c_scope_25051: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < CGlobals::na_cols2 {
                                                                'port_c_scope_25055: {
                                                                    jg = CGlobals::np_cols2
                                                                        * CGlobals::nblk2
                                                                        * (j / CGlobals::nblk2)
                                                                        + j % CGlobals::nblk2
                                                                        + (CGlobals::np_cols2
                                                                            + CGlobals::my_pcol2)
                                                                            % CGlobals::np_cols2
                                                                            * CGlobals::nblk2
                                                                        + 1 as ::core::ffi::c_int;
                                                                    *index_Snd_i
                                                                        .offset(k as isize) = ig;
                                                                    *index_Snd_j
                                                                        .offset(k as isize) = jg;
                                                                    *EVec_Snd.offset(
                                                                        (2 as ::core::ffi::c_int
                                                                            * k)
                                                                            as isize,
                                                                    ) = (*Hs2.offset(
                                                                        (j * CGlobals::na_rows2 + i)
                                                                            as isize,
                                                                    ))
                                                                    .r;
                                                                    *EVec_Snd
                                                                        .offset(
                                                                            (2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int)
                                                                                as isize,
                                                                        ) = (*Hs2.offset((j * CGlobals::na_rows2 + i) as isize)).i;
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
                                        'port_c_scope_24648: {
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_25001: {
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
                                                'port_c_scope_24961: {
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
                                                'port_c_scope_24944: {
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                }
                                            }
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_24904: {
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
                                                'port_c_scope_24864: {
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
                                                'port_c_scope_24847: {
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                }
                                            }
                                            if *Num_Snd_EV.offset(IDS as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_24804: {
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
                                                'port_c_scope_24761: {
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
                                                'port_c_scope_24741: {
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_24649: {
                                            'port_c_scope_24650: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *Num_Snd_EV.offset(IDS as isize) {
                                                    'port_c_scope_24654: {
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
                                    'port_c_scope_24537: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < *Num_Rcv_EV.offset(IDR as isize) {
                                            'port_c_scope_24541: {
                                                ig = *index_Rcv_i.offset(k as isize);
                                                jg = *index_Rcv_j.offset(k as isize);
                                                m = (jg - 1 as ::core::ffi::c_int)
                                                    * (*ie2.offset(myid2 as isize)
                                                        - *is2.offset(myid2 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    + ig
                                                    - *is2.offset(myid2 as isize);
                                                (*(*EVec1
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(m as isize))
                                                .r = *EVec_Rcv
                                                    .offset((2 as ::core::ffi::c_int * k) as isize);
                                                (*(*EVec1
                                                    .offset(0 as ::core::ffi::c_int as isize))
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
                    }
                }
            }
            kloop0 += 1;
        }
    }
    'port_c_scope_11151: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < T_knum {
            'port_c_scope_24408: {
                ID = *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize)
                    + *(*T_k_ID.offset(myworld1 as isize)).offset(kloop as isize);
                MPI_Bcast(
                    (*(*EIGEN.offset(0 as ::core::ffi::c_int as isize)).offset(kloop as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    MaxN + 1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            kloop += 1;
        }
    }
    let mut Beta_trial1: ::core::ffi::c_double = 0.;
    Beta_trial1 = 1.0f64 / kB / (3000.0f64 / eV2Hartree);
    po = 0 as ::core::ffi::c_int;
    loop_num = 0 as ::core::ffi::c_int;
    ChemP_MAX = 20.0f64;
    ChemP_MIN = -20.0f64;
    loop {
        'port_c_scope_24186: {
            loop_num += 1;
            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
            Num_State = 0.0f64;
            'port_c_scope_24199: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < T_knum {
                    'port_c_scope_24249: {
                        'port_c_scope_24250: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= MaxN {
                                'port_c_scope_24254: {
                                    x = (*(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(kloop as isize))
                                    .offset(l as isize)
                                        - CGlobals::ChemP)
                                        * Beta_trial1;
                                    if x <= -x_cut {
                                        x = -x_cut;
                                    }
                                    if x_cut <= x {
                                        x = x_cut;
                                    }
                                    FermiF = FermiFunc_NC(x, l);
                                    Num_State += FermiF
                                        * *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                }
                                l += 1;
                            }
                        }
                    }
                    kloop += 1;
                }
            }
            Num_State = Num_State / sum_weights;
            Dnum = TZ - Num_State - CGlobals::system_charge;
            if 0.0f64 <= Dnum {
                ChemP_MIN = CGlobals::ChemP;
            } else {
                ChemP_MAX = CGlobals::ChemP;
            }
            if fabs(Dnum) < 1.0e-12f64 {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int && loop_num < 1000 as ::core::ffi::c_int) {
            break;
        }
    }
    po = 0 as ::core::ffi::c_int;
    loop_num = 0 as ::core::ffi::c_int;
    ChemP_MAX = 20.0f64;
    ChemP_MIN = -20.0f64;
    loop {
        'port_c_scope_23991: {
            loop_num += 1;
            if loop_num != 1 as ::core::ffi::c_int {
                'port_c_scope_24156: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                }
            }
            Num_State = 0.0f64;
            'port_c_scope_24006: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < T_knum {
                    'port_c_scope_24060: {
                        'port_c_scope_24061: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= MaxN {
                                'port_c_scope_24065: {
                                    x = (*(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(kloop as isize))
                                    .offset(l as isize)
                                        - CGlobals::ChemP)
                                        * CGlobals::Beta;
                                    if x <= -x_cut {
                                        x = -x_cut;
                                    }
                                    if x_cut <= x {
                                        x = x_cut;
                                    }
                                    FermiF = FermiFunc_NC(x, l);
                                    Num_State += FermiF
                                        * *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                }
                                l += 1;
                            }
                        }
                    }
                    kloop += 1;
                }
            }
            Num_State = Num_State / sum_weights;
            Dnum = TZ - Num_State - CGlobals::system_charge;
            if 0.0f64 <= Dnum {
                ChemP_MIN = CGlobals::ChemP;
            } else {
                ChemP_MAX = CGlobals::ChemP;
            }
            if fabs(Dnum) < 1.0e-12f64 {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int && loop_num < 1000 as ::core::ffi::c_int) {
            break;
        }
    }
    if CGlobals::Solver == 4 as ::core::ffi::c_int
        && CGlobals::TRAN_ChemP_Band == 0 as ::core::ffi::c_int
    {
        CGlobals::ChemP = 0.5f64
            * (CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize]
                + CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize]);
    }
    *Eele0.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
    *Eele0.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
    'port_c_scope_11169: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < T_knum {
            'port_c_scope_23838: {
                'port_c_scope_23839: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= MaxN {
                        'port_c_scope_23843: {
                            x = (*(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                .offset(kloop as isize))
                            .offset(l as isize)
                                - CGlobals::ChemP)
                                * CGlobals::Beta;
                            if x <= -x_cut {
                                x = -x_cut;
                            }
                            if x_cut <= x {
                                x = x_cut;
                            }
                            FermiF = FermiFunc_NC(x, l);
                            *Eele0.offset(0 as ::core::ffi::c_int as isize) += FermiF
                                * *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(kloop as isize))
                                .offset(l as isize)
                                * *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                        }
                        l += 1;
                    }
                }
            }
            kloop += 1;
        }
    }
    *Eele0.offset(0 as ::core::ffi::c_int as isize) =
        *Eele0.offset(0 as ::core::ffi::c_int as isize) / sum_weights;
    CGlobals::Uele = *Eele0.offset(0 as ::core::ffi::c_int as isize);
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_23790: {
            printf(
                b"myid0=%2d ChemP=%lf, Eele0[0]=%lf, Eele0[1]=%lf\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid0,
                CGlobals::ChemP,
                *Eele0.offset(0 as ::core::ffi::c_int as isize),
                *Eele0.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_22915: {
            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_23103: {
                    'port_c_scope_23386: {
                        MA_AN = 1 as ::core::ffi::c_int;
                        while MA_AN <= CGlobals::Matomnum {
                            'port_c_scope_23390: {
                                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                Anum = *MP.offset(GA_AN as isize);
                                'port_c_scope_23395: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_23399: {
                                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            Bnum = *MP.offset(GB_AN as isize);
                                            'port_c_scope_23404: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_23408: {
                                                        'port_c_scope_23409: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_23413: {
                                                                    *(*(*(*(*CDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*EDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*EDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*EDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*EDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*(*CGlobals::iDM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*(*CGlobals::iDM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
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
                                        LB_AN += 1;
                                    }
                                }
                            }
                            MA_AN += 1;
                        }
                    }
                }
            } else if strcasecmp(mode, b"ParDM\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_23106: {
                    'port_c_scope_23107: {
                        MA_AN = 1 as ::core::ffi::c_int;
                        while MA_AN <= CGlobals::Matomnum {
                            'port_c_scope_23111: {
                                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                Anum = *MP.offset(GA_AN as isize);
                                'port_c_scope_23116: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_23120: {
                                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            Bnum = *MP.offset(GB_AN as isize);
                                            'port_c_scope_23125: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_23129: {
                                                        'port_c_scope_23130: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_23134: {
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CGlobals::iParDM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                    *(*(*(*(*CGlobals::iParDM
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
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
                                        LB_AN += 1;
                                    }
                                }
                            }
                            MA_AN += 1;
                        }
                    }
                }
            }
            kloop = S_knum;
            k1 = *T_KGrids1.offset(kloop as isize);
            k2 = *T_KGrids2.offset(kloop as isize);
            k3 = *T_KGrids3.offset(kloop as isize);
            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_22923: {
                    Calc_DM_Band_non_collinear(
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        myid0,
                        myid2,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        MaxN,
                        k1,
                        k2,
                        k3,
                        CDM,
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        EDM,
                        *(*EIGEN.offset(0 as ::core::ffi::c_int as isize)).offset(kloop as isize),
                        *EVec1.offset(0 as ::core::ffi::c_int as isize),
                        rDM11,
                        rDM22,
                        rDM12,
                        iDM12,
                        iDM11,
                        iDM22,
                        rEDM11,
                        rEDM22,
                    );
                }
            } else if strcasecmp(mode, b"ParDM\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_22926: {
                    Calc_ParDM_Band_non_collinear(
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        myid0,
                        myid2,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        MaxN,
                        k1,
                        k2,
                        k3,
                        CGlobals::ParDM,
                        CGlobals::iParDM,
                        *(*EIGEN.offset(0 as ::core::ffi::c_int as isize)).offset(kloop as isize),
                        *EVec1.offset(0 as ::core::ffi::c_int as isize),
                        rDM11,
                        rDM22,
                        rDM12,
                        iDM12,
                        iDM11,
                        iDM22,
                    );
                }
            }
        }
    }
    dtime(&raw mut EiloopTime);
    if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_22867: {
            printf(
                b"<Band_DFT>  Eigen, time=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                EiloopTime - SiloopTime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut SiloopTime);
    if all_knum != 1 as ::core::ffi::c_int {
        'port_c_scope_13975: {
            'port_c_scope_13976: {
                MA_AN = 1 as ::core::ffi::c_int;
                while MA_AN <= CGlobals::Matomnum {
                    'port_c_scope_22493: {
                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_22498: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_22502: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    'port_c_scope_22507: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_22511: {
                                                'port_c_scope_22512: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_22516: {
                                                            *(*(*(*(*CDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*CDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*CDM.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*CDM.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*EDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*EDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*EDM.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*EDM.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*(*CGlobals::iDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            *(*(*(*(*(*CGlobals::iDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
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
                                LB_AN += 1;
                            }
                        }
                    }
                    MA_AN += 1;
                }
            }
            'port_c_scope_13977: {
                kloop0 = 0 as ::core::ffi::c_int;
                while kloop0 < max_num_kloop0 {
                    'port_c_scope_18452: {
                        if kloop0 < num_kloop0 {
                            'port_c_scope_22440: {
                                kloop = S_knum + kloop0;
                                k1 = *T_KGrids1.offset(kloop as isize);
                                k2 = *T_KGrids2.offset(kloop as isize);
                                k3 = *T_KGrids3.offset(kloop as isize);
                            }
                        }
                        'port_c_scope_18455: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                'port_c_scope_22408: {
                                    *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                }
                                i += 1;
                            }
                        }
                        Construct_Band_Ms(0 as ::core::ffi::c_int, CntOLP, H1, Cs, MP, k1, k2, k3);
                        if kloop0 < num_kloop0 {
                            'port_c_scope_21975: {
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
                                if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int
                                    || numprocs2 < 5 as ::core::ffi::c_int
                                {
                                    'port_c_scope_22252: {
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
                                    'port_c_scope_22255: {
                                        let mut mpiworld: ::core::ffi::c_int = 0;
                                        mpiworld =
                                            MPI_Comm_c2f(*MPI_CommWD2.offset(myworld2 as isize));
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
                                    'port_c_scope_22181: {
                                        printf(
                                            b" myid0=%2d kloop %2d  k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            myid0,
                                            kloop,
                                            *T_KGrids1.offset(kloop as isize),
                                            *T_KGrids2.offset(kloop as isize),
                                            *T_KGrids3.offset(kloop as isize),
                                        );
                                        'port_c_scope_22183: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= n {
                                                'port_c_scope_22187: {
                                                    printf(
                                                        b"  Eigenvalues of OLP  %2d  %15.12f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        i,
                                                        *ko.offset(i as isize),
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_21984: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= n {
                                        'port_c_scope_22136: {
                                            if *ko.offset(l as isize) < 1.0e-10f64 {
                                                *ko.offset(l as isize) = 1.0e-10f64;
                                            }
                                            *ko.offset(l as isize) =
                                                1.0f64 / sqrt(*ko.offset(l as isize));
                                        }
                                        l += 1;
                                    }
                                }
                                'port_c_scope_21985: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows {
                                        'port_c_scope_22004: {
                                            'port_c_scope_22005: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::na_cols {
                                                    'port_c_scope_22009: {
                                                        jg = CGlobals::np_cols
                                                            * CGlobals::nblk
                                                            * (j / CGlobals::nblk)
                                                            + j % CGlobals::nblk
                                                            + (CGlobals::np_cols
                                                                + CGlobals::my_pcol)
                                                                % CGlobals::np_cols
                                                                * CGlobals::nblk
                                                            + 1 as ::core::ffi::c_int;
                                                        (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .r = (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .r * *ko.offset(jg as isize);
                                                        (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .i = (*Ss.offset(
                                                            (j * CGlobals::na_rows + i) as isize,
                                                        ))
                                                        .i * *ko.offset(jg as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                Overlap_Band_NC_Ss2(
                                    Ss,
                                    Ss2,
                                    *MPI_CommWD2.offset(myworld2 as isize),
                                );
                            }
                        }
                        'port_c_scope_18460: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::na_rows * CGlobals::na_cols {
                                'port_c_scope_21903: {
                                    *Hs11.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                    *Hs22.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                    *Hs12.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                }
                                i += 1;
                            }
                        }
                        Construct_Band_Ms(
                            0 as ::core::ffi::c_int,
                            *nh.offset(0 as ::core::ffi::c_int as isize),
                            H1,
                            Hs11,
                            MP,
                            k1,
                            k2,
                            k3,
                        );
                        Construct_Band_Ms(
                            0 as ::core::ffi::c_int,
                            *nh.offset(1 as ::core::ffi::c_int as isize),
                            H1,
                            Hs22,
                            MP,
                            k1,
                            k2,
                            k3,
                        );
                        Construct_Band_Ms(
                            0 as ::core::ffi::c_int,
                            *nh.offset(2 as ::core::ffi::c_int as isize),
                            H1,
                            Hs12,
                            MP,
                            k1,
                            k2,
                            k3,
                        );
                        Construct_Band_Ms(
                            1 as ::core::ffi::c_int,
                            *nh.offset(3 as ::core::ffi::c_int as isize),
                            H1,
                            Hs12,
                            MP,
                            k1,
                            k2,
                            k3,
                        );
                        Construct_Band_Ms(
                            1 as ::core::ffi::c_int,
                            *ImNL.offset(0 as ::core::ffi::c_int as isize),
                            H1,
                            Hs11,
                            MP,
                            k1,
                            k2,
                            k3,
                        );
                        Construct_Band_Ms(
                            1 as ::core::ffi::c_int,
                            *ImNL.offset(1 as ::core::ffi::c_int as isize),
                            H1,
                            Hs22,
                            MP,
                            k1,
                            k2,
                            k3,
                        );
                        Construct_Band_Ms(
                            1 as ::core::ffi::c_int,
                            *ImNL.offset(2 as ::core::ffi::c_int as isize),
                            H1,
                            Hs12,
                            MP,
                            k1,
                            k2,
                            k3,
                        );
                        if kloop0 < num_kloop0 {
                            'port_c_scope_18662: {
                                'port_c_scope_18663: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows * CGlobals::na_cols {
                                        *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                        i += 1;
                                    }
                                }
                                Cblacs_barrier(
                                    CGlobals::ictxt1,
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
                                    Hs11,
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
                                'port_c_scope_18666: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows * CGlobals::na_cols {
                                        *Hs11.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                        i += 1;
                                    }
                                }
                                Cblacs_barrier(
                                    CGlobals::ictxt1,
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
                                    Hs11,
                                    &raw mut ONE,
                                    &raw mut ONE,
                                    &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                                );
                                'port_c_scope_18669: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows * CGlobals::na_cols {
                                        *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                        i += 1;
                                    }
                                }
                                Cblacs_barrier(
                                    CGlobals::ictxt1,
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
                                    Hs12,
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
                                'port_c_scope_18672: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows * CGlobals::na_cols {
                                        *Hs12.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                        i += 1;
                                    }
                                }
                                Cblacs_barrier(
                                    CGlobals::ictxt1,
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
                                    Hs12,
                                    &raw mut ONE,
                                    &raw mut ONE,
                                    &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                                );
                                'port_c_scope_18675: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows * CGlobals::na_cols {
                                        *Cs.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                        i += 1;
                                    }
                                }
                                Cblacs_barrier(
                                    CGlobals::ictxt1,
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
                                    Hs22,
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
                                'port_c_scope_18678: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows * CGlobals::na_cols {
                                        *Hs22.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                        i += 1;
                                    }
                                }
                                Cblacs_barrier(
                                    CGlobals::ictxt1,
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
                                    Hs22,
                                    &raw mut ONE,
                                    &raw mut ONE,
                                    &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                                );
                                Hamiltonian_Band_NC_Hs2(
                                    Hs11,
                                    Hs22,
                                    Hs12,
                                    Hs2,
                                    *MPI_CommWD2.offset(myworld2 as isize),
                                );
                                MPI_Comm_split(
                                    *MPI_CommWD2.offset(myworld2 as isize),
                                    CGlobals::my_pcol2,
                                    CGlobals::my_prow2,
                                    &raw mut mpi_comm_rows,
                                );
                                MPI_Comm_split(
                                    *MPI_CommWD2.offset(myworld2 as isize),
                                    CGlobals::my_prow2,
                                    CGlobals::my_pcol2,
                                    &raw mut mpi_comm_cols,
                                );
                                mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
                                mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
                                if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int
                                    || numprocs2 < 5 as ::core::ffi::c_int
                                {
                                    'port_c_scope_19348: {
                                        solve_evp_complex_(
                                            &raw mut n2,
                                            &raw mut MaxN,
                                            Hs2,
                                            &raw mut CGlobals::na_rows2,
                                            ko.offset(1 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            Cs2,
                                            &raw mut CGlobals::na_rows2,
                                            &raw mut CGlobals::nblk2,
                                            &raw mut mpi_comm_rows_int,
                                            &raw mut mpi_comm_cols_int,
                                        );
                                    }
                                } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                                    'port_c_scope_19351: {
                                        let mut mpiworld: ::core::ffi::c_int = 0;
                                        mpiworld =
                                            MPI_Comm_c2f(*MPI_CommWD2.offset(myworld2 as isize));
                                        elpa_solve_evp_complex_2stage_double_impl_(
                                            &raw mut n2,
                                            &raw mut MaxN,
                                            Hs2,
                                            &raw mut CGlobals::na_rows2,
                                            ko.offset(1 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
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
                                    'port_c_scope_19303: {
                                        'port_c_scope_19304: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= MaxN {
                                                'port_c_scope_19308: {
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
                                'port_c_scope_18692: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= MaxN {
                                        'port_c_scope_19273: {
                                            *(*(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(kloop as isize))
                                            .offset(l as isize) = *ko.offset(l as isize);
                                        }
                                        l += 1;
                                    }
                                }
                                if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                                    && 0 as ::core::ffi::c_int <= kloop
                                    && kloop0 < num_kloop0
                                {
                                    'port_c_scope_19197: {
                                        printf(
                                            b" myid0=%2d  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            myid0,
                                            kloop,
                                            *T_KGrids1.offset(kloop as isize),
                                            *T_KGrids2.offset(kloop as isize),
                                            *T_KGrids3.offset(kloop as isize),
                                        );
                                        'port_c_scope_19199: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= n2 {
                                                'port_c_scope_19203: {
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
                                'port_c_scope_18695: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::na_rows2 * CGlobals::na_cols2 {
                                        'port_c_scope_19150: {
                                            (*Hs2.offset(k as isize)).r = 0.0f64;
                                            (*Hs2.offset(k as isize)).i = 0.0f64;
                                        }
                                        k += 1;
                                    }
                                }
                                Cblacs_barrier(
                                    CGlobals::ictxt1_2,
                                    b"A\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                );
                                pzgemm_(
                                    b"T\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"T\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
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
                                ID = 0 as ::core::ffi::c_int;
                                IDS = (myid2 + ID) % numprocs2;
                                IDR = (myid2 - ID + numprocs2) % numprocs2;
                                k = 0 as ::core::ffi::c_int;
                                'port_c_scope_18702: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::na_rows2 {
                                        'port_c_scope_18820: {
                                            ig = CGlobals::np_rows2
                                                * CGlobals::nblk2
                                                * (i / CGlobals::nblk2)
                                                + i % CGlobals::nblk2
                                                + (CGlobals::np_rows2 + CGlobals::my_prow2)
                                                    % CGlobals::np_rows2
                                                    * CGlobals::nblk2
                                                + 1 as ::core::ffi::c_int;
                                            if *is2.offset(IDS as isize) <= ig
                                                && ig <= *ie2.offset(IDS as isize)
                                            {
                                                'port_c_scope_18824: {
                                                    'port_c_scope_18825: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::na_cols2 {
                                                            'port_c_scope_18829: {
                                                                jg = CGlobals::np_cols2
                                                                    * CGlobals::nblk2
                                                                    * (j / CGlobals::nblk2)
                                                                    + j % CGlobals::nblk2
                                                                    + (CGlobals::np_cols2
                                                                        + CGlobals::my_pcol2)
                                                                        % CGlobals::np_cols2
                                                                        * CGlobals::nblk2
                                                                    + 1 as ::core::ffi::c_int;
                                                                *index_Snd_i.offset(k as isize) =
                                                                    ig;
                                                                *index_Snd_j.offset(k as isize) =
                                                                    jg;
                                                                *EVec_Snd.offset(
                                                                    (2 as ::core::ffi::c_int * k)
                                                                        as isize,
                                                                ) = (*Hs2.offset(
                                                                    (j * CGlobals::na_rows2 + i)
                                                                        as isize,
                                                                ))
                                                                .r;
                                                                *EVec_Snd.offset(
                                                                    (2 as ::core::ffi::c_int * k
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) = (*Hs2.offset(
                                                                    (j * CGlobals::na_rows2 + i)
                                                                        as isize,
                                                                ))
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
                                'port_c_scope_18703: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < *Num_Rcv_EV.offset(IDR as isize) {
                                        'port_c_scope_18707: {
                                            ig = *index_Snd_i.offset(k as isize);
                                            jg = *index_Snd_j.offset(k as isize);
                                            m = (jg - 1 as ::core::ffi::c_int)
                                                * (*ie2.offset(myid2 as isize)
                                                    - *is2.offset(myid2 as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                + ig
                                                - *is2.offset(myid2 as isize);
                                            (*(*EVec1.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(m as isize))
                                            .r = *EVec_Snd
                                                .offset((2 as ::core::ffi::c_int * k) as isize);
                                            (*(*EVec1.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(m as isize))
                                            .i = *EVec_Snd.offset(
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
                        if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                            == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_18491: {
                                Calc_DM_Band_non_collinear(
                                    (kloop0 < num_kloop0) as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    myid0,
                                    myid2,
                                    size_H1,
                                    is2,
                                    ie2,
                                    MP,
                                    n,
                                    n2,
                                    MaxN,
                                    k1,
                                    k2,
                                    k3,
                                    CDM,
                                    *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                                    EDM,
                                    *(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(kloop as isize),
                                    *EVec1.offset(0 as ::core::ffi::c_int as isize),
                                    rDM11,
                                    rDM22,
                                    rDM12,
                                    iDM12,
                                    iDM11,
                                    iDM22,
                                    rEDM11,
                                    rEDM22,
                                );
                            }
                        } else if strcasecmp(
                            mode,
                            b"ParDM\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_18494: {
                                Calc_ParDM_Band_non_collinear(
                                    (kloop0 < num_kloop0) as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    myid0,
                                    myid2,
                                    size_H1,
                                    is2,
                                    ie2,
                                    MP,
                                    n,
                                    n2,
                                    MaxN,
                                    k1,
                                    k2,
                                    k3,
                                    CGlobals::ParDM,
                                    CGlobals::iParDM,
                                    *(*EIGEN.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(kloop as isize),
                                    *EVec1.offset(0 as ::core::ffi::c_int as isize),
                                    rDM11,
                                    rDM22,
                                    rDM12,
                                    iDM12,
                                    iDM11,
                                    iDM22,
                                );
                            }
                        }
                    }
                    kloop0 += 1;
                }
            }
            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_13980: {
                    Calc_DM_Band_non_collinear(
                        0 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        myid0,
                        myid2,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        MaxN,
                        k1,
                        k2,
                        k3,
                        CDM,
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        EDM,
                        *(*EIGEN.offset(0 as ::core::ffi::c_int as isize)).offset(kloop as isize),
                        *EVec1.offset(0 as ::core::ffi::c_int as isize),
                        rDM11,
                        rDM22,
                        rDM12,
                        iDM12,
                        iDM11,
                        iDM22,
                        rEDM11,
                        rEDM22,
                    );
                }
            } else if strcasecmp(mode, b"ParDM\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_13983: {
                    Calc_ParDM_Band_non_collinear(
                        0 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        myid0,
                        myid2,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        n2,
                        MaxN,
                        k1,
                        k2,
                        k3,
                        CGlobals::ParDM,
                        CGlobals::iParDM,
                        *(*EIGEN.offset(0 as ::core::ffi::c_int as isize)).offset(kloop as isize),
                        *EVec1.offset(0 as ::core::ffi::c_int as isize),
                        rDM11,
                        rDM22,
                        rDM12,
                        iDM12,
                        iDM11,
                        iDM22,
                    );
                }
            }
        }
    }
    dtime(&raw mut EiloopTime);
    if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_13940: {
            printf(
                b"<Band_DFT>  DM, time=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                EiloopTime - SiloopTime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dum = 1.0f64 / sum_weights;
    'port_c_scope_11184: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_13001: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_13006: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_13010: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                                == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_13017: {
                                    'port_c_scope_13335: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_13339: {
                                                'port_c_scope_13340: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_13344: {
                                                            *(*(*(*(*CDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*CDM
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*CDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*CDM
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*CDM.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*CDM
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*CDM.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*CDM
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*EDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*EDM
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*EDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*EDM
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*EDM.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*EDM
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*EDM.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = *(*(*(*(*EDM
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize)
                                                                * dum;
                                                            *(*(*(*(*(*CGlobals::iDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
                                                            *(*(*(*(*(*CGlobals::iDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            } else if strcasecmp(
                                mode,
                                b"ParDM\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_13020: {
                                    'port_c_scope_13021: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_13025: {
                                                'port_c_scope_13026: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_13030: {
                                                            *(*(*(*(*CGlobals::ParDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::ParDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
                                                            *(*(*(*(*CGlobals::ParDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::ParDM
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
                                                            *(*(*(*(*CGlobals::ParDM.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::ParDM
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
                                                            *(*(*(*(*CGlobals::ParDM.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::ParDM
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
                                                            *(*(*(*(*CGlobals::iParDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::iParDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
                                                            *(*(*(*(*CGlobals::iParDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::iParDM
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * dum;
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
            MA_AN += 1;
        }
    }
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11920: {
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_11922: {
                MA_AN = 1 as ::core::ffi::c_int;
                while MA_AN <= CGlobals::Matomnum {
                    'port_c_scope_12310: {
                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_12314: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_12318: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(j as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Constraint_NCS_switch
                                            == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_12324: {
                                            'port_c_scope_12665: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_12669: {
                                                        'port_c_scope_12670: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_12674: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize] = My_Eele1[0
                                                                        as ::core::ffi::c_int as usize]
                                                                        + *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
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
                                        'port_c_scope_12325: {
                                            'port_c_scope_12326: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_12330: {
                                                        'port_c_scope_12331: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_12335: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize] = My_Eele1[0
                                                                        as ::core::ffi::c_int as usize]
                                                                        + *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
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
            MPI_Barrier(CGlobals::mpi_comm_level1);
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
            *Eele1.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
                'port_c_scope_12215: {
                    printf(
                        b"Eele00=%15.12f Eele01=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                        *Eele0.offset(1 as ::core::ffi::c_int as isize),
                    );
                    printf(
                        b"Eele10=%15.12f Eele11=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                        *Eele1.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
            }
            if myid0 == Host_ID {
                'port_c_scope_11929: {
                    strcpy(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b".EV\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                    );
                    fp_EV = fopen(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp_EV.is_null() {
                        'port_c_scope_11934: {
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
                                b"           Eigenvalues (Hartree) of SCF KS-eq.           \n\0"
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
                                b"   Eigenvalues\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_11960: {
                                kloop = 0 as ::core::ffi::c_int;
                                while kloop < T_knum {
                                    'port_c_scope_11970: {
                                        if (0 as ::core::ffi::c_int)
                                            < *T_k_op.offset(kloop as isize)
                                        {
                                            'port_c_scope_11973: {
                                                fprintf(
                                                    fp_EV,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                fprintf(
                                                    fp_EV,
                                                    b"   kloop=%i\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    kloop,
                                                );
                                                fprintf(
                                                    fp_EV,
                                                    b"   k1=%10.5f k2=%10.5f k3=%10.5f\n\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *T_KGrids1.offset(kloop as isize),
                                                    *T_KGrids2.offset(kloop as isize),
                                                    *T_KGrids3.offset(kloop as isize),
                                                );
                                                'port_c_scope_11977: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= MaxN {
                                                        'port_c_scope_11981: {
                                                            fprintf(
                                                                fp_EV,
                                                                b"%5d  %18.14f\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                l,
                                                                *(*(*EIGEN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(kloop as isize))
                                                                .offset(l as isize),
                                                            );
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    kloop += 1;
                                }
                            }
                            fclose(fp_EV);
                        }
                    } else {
                        'port_c_scope_11935: {
                            printf(
                                b"Failure of saving the EV file.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fclose(fp_EV);
                        }
                    }
                }
            }
        }
    }
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    'port_c_scope_11189: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11875: {
                free(*CGlobals::ReEVec_i1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ReEVec_i1 as *mut ::core::ffi::c_void);
    'port_c_scope_11191: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11842: {
                free(*CGlobals::ImEVec_i1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ImEVec_i1 as *mut ::core::ffi::c_void);
    'port_c_scope_11193: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11809: {
                free(*CGlobals::ReEVec_i2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ReEVec_i2 as *mut ::core::ffi::c_void);
    'port_c_scope_11195: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11776: {
                free(*CGlobals::ImEVec_i2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ImEVec_i2 as *mut ::core::ffi::c_void);
    'port_c_scope_11197: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11743: {
                free(*CGlobals::ReEVec_j1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ReEVec_j1 as *mut ::core::ffi::c_void);
    'port_c_scope_11199: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11710: {
                free(*CGlobals::ImEVec_j1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ImEVec_j1 as *mut ::core::ffi::c_void);
    'port_c_scope_11201: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11677: {
                free(*CGlobals::ReEVec_j2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ReEVec_j2 as *mut ::core::ffi::c_void);
    'port_c_scope_11203: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11643: {
                free(*CGlobals::ImEVec_j2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ImEVec_j2 as *mut ::core::ffi::c_void);
    free(rDM11 as *mut ::core::ffi::c_void);
    free(rDM22 as *mut ::core::ffi::c_void);
    free(rDM12 as *mut ::core::ffi::c_void);
    free(iDM11 as *mut ::core::ffi::c_void);
    free(iDM22 as *mut ::core::ffi::c_void);
    free(iDM12 as *mut ::core::ffi::c_void);
    free(rEDM11 as *mut ::core::ffi::c_void);
    free(rEDM22 as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(Num_Snd_EV as *mut ::core::ffi::c_void);
    free(Num_Rcv_EV as *mut ::core::ffi::c_void);
    free(index_Snd_i as *mut ::core::ffi::c_void);
    free(index_Snd_j as *mut ::core::ffi::c_void);
    free(EVec_Snd as *mut ::core::ffi::c_void);
    free(index_Rcv_i as *mut ::core::ffi::c_void);
    free(index_Rcv_j as *mut ::core::ffi::c_void);
    free(EVec_Rcv as *mut ::core::ffi::c_void);
    firsttime = 0 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Construct_Band_Ms(
    mut cpx_flag: ::core::ffi::c_int,
    mut Mat: *mut *mut *mut *mut ::core::ffi::c_double,
    mut M1: *mut ::core::ffi::c_double,
    mut Ms: *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut tnum: ::core::ffi::c_int = 0;
    let mut num_orbitals: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_Matomnum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut AStime: ::core::ffi::c_double = 0.;
    let mut AEtime: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut il: ::core::ffi::c_int = 0;
    let mut jl: ::core::ffi::c_int = 0;
    let mut prow: ::core::ffi::c_int = 0;
    let mut pcol: ::core::ffi::c_int = 0;
    let mut brow: ::core::ffi::c_int = 0;
    let mut bcol: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    My_Matomnum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    order_GA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_21528: {
            PrintMemory(
                b"Construct_Band_Ms: My_NZeros\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: SP_NZeros\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: SP_Atoms\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: is1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: ie1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: is2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT_NonCol: order_GA\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul((CGlobals::atomnum + 2 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    firsttime = 1 as ::core::ffi::c_int;
    *My_NZeros.offset(myid as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20093: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_21409: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_21414: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_21431: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            num += tnoB;
                        }
                        LB_AN += 1;
                    }
                }
                *My_NZeros.offset(myid as isize) += tnoA * num;
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_20094: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21374: {
                MPI_Bcast(
                    My_NZeros.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    tnum = 0 as ::core::ffi::c_int;
    'port_c_scope_20096: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21350: {
                tnum += *My_NZeros.offset(ID as isize);
            }
            ID += 1;
        }
    }
    *is1.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    *ie1.offset(0 as ::core::ffi::c_int as isize) =
        *My_NZeros.offset(0 as ::core::ffi::c_int as isize) - 1 as ::core::ffi::c_int;
    'port_c_scope_20099: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21281: {
                *is1.offset(ID as isize) =
                    *ie1.offset((ID - 1 as ::core::ffi::c_int) as isize) + 1 as ::core::ffi::c_int;
                *ie1.offset(ID as isize) = *is1.offset(ID as isize)
                    + *My_NZeros.offset(ID as isize)
                    - 1 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    *My_Matomnum.offset(myid as isize) = CGlobals::Matomnum;
    'port_c_scope_20101: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21238: {
                MPI_Bcast(
                    My_Matomnum.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    *is2.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    'port_c_scope_20103: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21196: {
                *is2.offset(ID as isize) = *is2.offset((ID - 1 as ::core::ffi::c_int) as isize)
                    + *My_Matomnum.offset((ID - 1 as ::core::ffi::c_int) as isize);
            }
            ID += 1;
        }
    }
    'port_c_scope_20104: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_21162: {
                *order_GA.offset(
                    (*is2.offset(myid as isize) + MA_AN - 1 as ::core::ffi::c_int) as isize,
                ) = *CGlobals::M2G.offset(MA_AN as isize);
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_20105: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21114: {
                MPI_Bcast(
                    order_GA.offset(*is2.offset(ID as isize) as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    *My_Matomnum.offset(ID as isize),
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_20107: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_21072: {
                *MP.offset(i as isize) = Anum;
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    'port_c_scope_20109: {
        i = 0 as ::core::ffi::c_int;
        while i < tnum {
            *M1.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    k = *is1.offset(myid as isize);
    'port_c_scope_20111: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_20896: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_20900: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_20904: {
                            'port_c_scope_20905: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_20909: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_20913: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_20917: {
                                                    *M1.offset(k as isize) = *(*(*(*Mat
                                                        .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    k += 1;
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
    MPI_Allreduce(
        MPI_IN_PLACE,
        M1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        tnum,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    k = 0 as ::core::ffi::c_int;
    'port_c_scope_20118: {
        AN = 1 as ::core::ffi::c_int;
        while AN <= CGlobals::atomnum {
            'port_c_scope_20221: {
                GA_AN = *order_GA.offset(AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_20226: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_20230: {
                            'port_c_scope_20231: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_20235: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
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
                                        'port_c_scope_20247: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_20251: {
                                                    ig = Anum + i;
                                                    jg = Bnum + j;
                                                    brow = (ig - 1 as ::core::ffi::c_int)
                                                        / CGlobals::nblk;
                                                    bcol = (jg - 1 as ::core::ffi::c_int)
                                                        / CGlobals::nblk;
                                                    prow = brow % CGlobals::np_rows;
                                                    pcol = bcol % CGlobals::np_cols;
                                                    if CGlobals::my_prow == prow
                                                        && CGlobals::my_pcol == pcol
                                                    {
                                                        'port_c_scope_20264: {
                                                            il = (brow / CGlobals::np_rows
                                                                + 1 as ::core::ffi::c_int)
                                                                * CGlobals::nblk
                                                                + 1 as ::core::ffi::c_int;
                                                            jl = (bcol / CGlobals::np_cols
                                                                + 1 as ::core::ffi::c_int)
                                                                * CGlobals::nblk
                                                                + 1 as ::core::ffi::c_int;
                                                            if (CGlobals::my_prow
                                                                + CGlobals::np_rows)
                                                                % CGlobals::np_rows
                                                                >= brow % CGlobals::np_rows
                                                            {
                                                                'port_c_scope_20451: {
                                                                    if CGlobals::my_prow == prow {
                                                                        'port_c_scope_20462: {
                                                                            il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                        }
                                                                    }
                                                                    il = il - CGlobals::nblk;
                                                                }
                                                            }
                                                            if (CGlobals::my_pcol
                                                                + CGlobals::np_cols)
                                                                % CGlobals::np_cols
                                                                >= bcol % CGlobals::np_cols
                                                            {
                                                                'port_c_scope_20398: {
                                                                    if CGlobals::my_pcol == pcol {
                                                                        'port_c_scope_20410: {
                                                                            jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                        }
                                                                    }
                                                                    jl = jl - CGlobals::nblk;
                                                                }
                                                            }
                                                            if cpx_flag == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_20271: {
                                                                    (*Ms
                                                                        .offset(
                                                                            ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r += *M1.offset(k as isize) * co;
                                                                    (*Ms
                                                                        .offset(
                                                                            ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += *M1.offset(k as isize) * si;
                                                                }
                                                            } else if cpx_flag
                                                                == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_20274: {
                                                                    (*Ms
                                                                        .offset(
                                                                            ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .r -= *M1.offset(k as isize) * si;
                                                                    (*Ms
                                                                        .offset(
                                                                            ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                        ))
                                                                        .i += *M1.offset(k as isize) * co;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    k += 1;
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
            AN += 1;
        }
    }
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(My_Matomnum as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(order_GA as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_DM_Band_non_collinear(
    mut calc_flag: ::core::ffi::c_int,
    mut store_flag: ::core::ffi::c_int,
    mut myid0: ::core::ffi::c_int,
    mut myid2: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut iDM0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut EVec1: *mut dcomplex,
    mut rDM11: *mut ::core::ffi::c_double,
    mut rDM22: *mut ::core::ffi::c_double,
    mut rDM12: *mut ::core::ffi::c_double,
    mut iDM12: *mut ::core::ffi::c_double,
    mut iDM11: *mut ::core::ffi::c_double,
    mut iDM22: *mut ::core::ffi::c_double,
    mut rEDM11: *mut ::core::ffi::c_double,
    mut rEDM22: *mut ::core::ffi::c_double,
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
    let mut Rn: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut ReA: ::core::ffi::c_double = 0.;
    let mut ReB: ::core::ffi::c_double = 0.;
    let mut ReC: ::core::ffi::c_double = 0.;
    let mut ImA: ::core::ffi::c_double = 0.;
    let mut ImB: ::core::ffi::c_double = 0.;
    let mut ImC: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut d4: ::core::ffi::c_double = 0.;
    let mut d5: ::core::ffi::c_double = 0.;
    let mut d6: ::core::ffi::c_double = 0.;
    let mut d7: ::core::ffi::c_double = 0.;
    let mut d8: ::core::ffi::c_double = 0.;
    let mut d9: ::core::ffi::c_double = 0.;
    let mut d10: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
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
    if calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_17036: {
            po = 0 as ::core::ffi::c_int;
            kmin = *is2.offset(myid2 as isize);
            kmax = *ie2.offset(myid2 as isize);
            'port_c_scope_17040: {
                k = *is2.offset(myid2 as isize);
                while k <= *ie2.offset(myid2 as isize) {
                    'port_c_scope_18220: {
                        x = (*ko.offset(k as isize) - CGlobals::ChemP) * CGlobals::Beta;
                        if x <= -max_x {
                            x = -max_x;
                        }
                        if max_x <= x {
                            x = max_x;
                        }
                        FermiF = FermiFunc_NC(x, k);
                        tmp1 = sqrt(FermiF);
                        'port_c_scope_18226: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n2 {
                                'port_c_scope_18255: {
                                    i = (i1 - 1 as ::core::ffi::c_int)
                                        * (*ie2.offset(myid2 as isize)
                                            - *is2.offset(myid2 as isize)
                                            + 1 as ::core::ffi::c_int)
                                        + k
                                        - *is2.offset(myid2 as isize);
                                    (*EVec1.offset(i as isize)).r *= tmp1;
                                    (*EVec1.offset(i as isize)).i *= tmp1;
                                }
                                i1 += 1;
                            }
                        }
                        if FermiF < FermiEps && po == 0 as ::core::ffi::c_int {
                            'port_c_scope_18229: {
                                kmax = k;
                                po = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    k += 1;
                }
            }
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_17042: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_17046: {
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_17050: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tnoA {
                                'port_c_scope_18000: {
                                    i1 = (Anum + i - 1 as ::core::ffi::c_int)
                                        * (*ie2.offset(myid2 as isize)
                                            - *is2.offset(myid2 as isize)
                                            + 1 as ::core::ffi::c_int)
                                        - *is2.offset(myid2 as isize);
                                    i2 = (Anum + i + n - 1 as ::core::ffi::c_int)
                                        * (*ie2.offset(myid2 as isize)
                                            - *is2.offset(myid2 as isize)
                                            + 1 as ::core::ffi::c_int)
                                        - *is2.offset(myid2 as isize);
                                    'port_c_scope_18003: {
                                        k = kmin;
                                        while k <= kmax {
                                            'port_c_scope_18007: {
                                                *(*CGlobals::ReEVec_i1.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i1 + k) as isize)).r;
                                                *(*CGlobals::ImEVec_i1.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i1 + k) as isize)).i;
                                                *(*CGlobals::ReEVec_i2.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i2 + k) as isize)).r;
                                                *(*CGlobals::ImEVec_i2.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i2 + k) as isize)).i;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_17051: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_17055: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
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
                                    'port_c_scope_17067: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < tnoB {
                                            'port_c_scope_17673: {
                                                j1 = (Bnum + j - 1 as ::core::ffi::c_int)
                                                    * (*ie2.offset(myid2 as isize)
                                                        - *is2.offset(myid2 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    - *is2.offset(myid2 as isize);
                                                j2 = (Bnum + j + n - 1 as ::core::ffi::c_int)
                                                    * (*ie2.offset(myid2 as isize)
                                                        - *is2.offset(myid2 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    - *is2.offset(myid2 as isize);
                                                'port_c_scope_17676: {
                                                    k = kmin;
                                                    while k <= kmax {
                                                        'port_c_scope_17680: {
                                                            *(*CGlobals::ReEVec_j1
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j1 + k) as isize))
                                                            .r;
                                                            *(*CGlobals::ImEVec_j1
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j1 + k) as isize))
                                                            .i;
                                                            *(*CGlobals::ReEVec_j2
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j2 + k) as isize))
                                                            .r;
                                                            *(*CGlobals::ImEVec_j2
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j2 + k) as isize))
                                                            .i;
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                    'port_c_scope_17068: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_17072: {
                                                'port_c_scope_17073: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_17077: {
                                                            d1 = 0.0f64;
                                                            d2 = 0.0f64;
                                                            d3 = 0.0f64;
                                                            d4 = 0.0f64;
                                                            d5 = 0.0f64;
                                                            d6 = 0.0f64;
                                                            d7 = 0.0f64;
                                                            d8 = 0.0f64;
                                                            d9 = 0.0f64;
                                                            d10 = 0.0f64;
                                                            'port_c_scope_17088: {
                                                                k = kmin;
                                                                while k <= kmax {
                                                                    'port_c_scope_17251: {
                                                                        ReA = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ReEVec_j1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            + *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ImEVec_j1
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ImA = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ImEVec_j1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            - *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ReEVec_j1
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ReB = *(*CGlobals::ReEVec_i2
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ReEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            + *(*CGlobals::ImEVec_i2.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ImEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ImB = *(*CGlobals::ReEVec_i2
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ImEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            - *(*CGlobals::ImEVec_i2.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ReEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ReC = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ReEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            + *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ImEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ImC = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ImEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            - *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ReEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        d1 += ReA;
                                                                        d2 += ImA;
                                                                        d3 += ReB;
                                                                        d4 += ImB;
                                                                        d5 += ReC;
                                                                        d6 += ImC;
                                                                        d7 += ReA
                                                                            * *ko
                                                                                .offset(k as isize);
                                                                        d8 += ImA
                                                                            * *ko
                                                                                .offset(k as isize);
                                                                        d9 += ReB
                                                                            * *ko
                                                                                .offset(k as isize);
                                                                        d10 += ImB
                                                                            * *ko
                                                                                .offset(k as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            *rDM11.offset(p as isize) +=
                                                                co * d1 - si * d2;
                                                            *rDM22.offset(p as isize) +=
                                                                co * d3 - si * d4;
                                                            *rDM12.offset(p as isize) +=
                                                                co * d5 - si * d6;
                                                            *iDM12.offset(p as isize) +=
                                                                co * d6 + si * d5;
                                                            *iDM11.offset(p as isize) +=
                                                                co * d2 + si * d1;
                                                            *iDM22.offset(p as isize) +=
                                                                co * d4 + si * d3;
                                                            *rEDM11.offset(p as isize) +=
                                                                co * d7 - si * d8;
                                                            *rEDM22.offset(p as isize) +=
                                                                co * d9 - si * d10;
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
    if store_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16278: {
            MPI_Allreduce(
                MPI_IN_PLACE,
                rDM11 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                rDM22 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                rDM12 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                iDM11 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                iDM22 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                iDM12 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                rEDM11 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                rEDM22 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_16291: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_16317: {
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        ID = *CGlobals::G2ID.offset(GA_AN as isize);
                        'port_c_scope_16323: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_16327: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    if myid0 == ID {
                                        'port_c_scope_16334: {
                                            'port_c_scope_16370: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_16374: {
                                                        'port_c_scope_16375: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_16379: {
                                                                    *(*(*(*(*CDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rDM11.offset(p as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rDM22.offset(p as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rDM12.offset(p as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *iDM12.offset(p as isize);
                                                                    *(*(*(*(*iDM0.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *iDM11.offset(p as isize);
                                                                    *(*(*(*(*iDM0.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *iDM22.offset(p as isize);
                                                                    *(*(*(*(*EDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rEDM11.offset(p as isize);
                                                                    *(*(*(*(*EDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rEDM22.offset(p as isize);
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
                                        'port_c_scope_16335: {
                                            'port_c_scope_16336: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_16340: {
                                                        'port_c_scope_16341: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_16345: {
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
        }
    }
    dtime(&raw mut etime);
    return etime - stime;
}
#[no_mangle]
pub unsafe extern "C" fn Calc_ParDM_Band_non_collinear(
    mut calc_flag: ::core::ffi::c_int,
    mut store_flag: ::core::ffi::c_int,
    mut myid0: ::core::ffi::c_int,
    mut myid2: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut EVec1: *mut dcomplex,
    mut rDM11: *mut ::core::ffi::c_double,
    mut rDM22: *mut ::core::ffi::c_double,
    mut rDM12: *mut ::core::ffi::c_double,
    mut iDM12: *mut ::core::ffi::c_double,
    mut iDM11: *mut ::core::ffi::c_double,
    mut iDM22: *mut ::core::ffi::c_double,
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
    let mut Rn: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut ReA: ::core::ffi::c_double = 0.;
    let mut ReB: ::core::ffi::c_double = 0.;
    let mut ReC: ::core::ffi::c_double = 0.;
    let mut ImA: ::core::ffi::c_double = 0.;
    let mut ImB: ::core::ffi::c_double = 0.;
    let mut ImC: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut d4: ::core::ffi::c_double = 0.;
    let mut d5: ::core::ffi::c_double = 0.;
    let mut d6: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut windowF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut e: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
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
    windowF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n2 + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    if calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_14769: {
            po = 0 as ::core::ffi::c_int;
            kmin = *is2.offset(myid2 as isize);
            kmax = *ie2.offset(myid2 as isize);
            'port_c_scope_14773: {
                k = kmin;
                while k <= kmax {
                    'port_c_scope_15875: {
                        if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                            'port_c_scope_15878: {
                                let mut in0: ::core::ffi::c_double = 0.;
                                let mut in1: ::core::ffi::c_double = 0.;
                                let mut out0: ::core::ffi::c_double = 0.;
                                let mut out1: ::core::ffi::c_double = 0.;
                                out0 = CGlobals::CWF_disentangling_Erange
                                    [0 as ::core::ffi::c_int as usize];
                                in0 = CGlobals::CWF_disentangling_Erange
                                    [1 as ::core::ffi::c_int as usize];
                                in1 = CGlobals::CWF_disentangling_Erange
                                    [2 as ::core::ffi::c_int as usize];
                                out1 = CGlobals::CWF_disentangling_Erange
                                    [3 as ::core::ffi::c_int as usize];
                                e = *ko.offset(k as isize);
                                *windowF.offset(k as isize) =
                                    weight_CWF2(e, CGlobals::ChemP, in0, in1, out0, out1);
                            }
                        } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                            'port_c_scope_15881: {
                                e = *ko.offset(k as isize);
                                b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
                                b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
                                e0 = CGlobals::CWF_disentangling_Erange
                                    [0 as ::core::ffi::c_int as usize]
                                    + CGlobals::ChemP;
                                e1 = CGlobals::CWF_disentangling_Erange
                                    [1 as ::core::ffi::c_int as usize]
                                    + CGlobals::ChemP;
                                *windowF.offset(k as isize) = 1.0f64
                                    / (exp(b0 * (e0 - e)) + 1.0f64)
                                    * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                                    + CGlobals::CWF_disentangling_smearing_bound;
                            }
                        }
                    }
                    k += 1;
                }
            }
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_14775: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_14779: {
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_14783: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tnoA {
                                'port_c_scope_15655: {
                                    i1 = (Anum + i - 1 as ::core::ffi::c_int)
                                        * (*ie2.offset(myid2 as isize)
                                            - *is2.offset(myid2 as isize)
                                            + 1 as ::core::ffi::c_int)
                                        - *is2.offset(myid2 as isize);
                                    i2 = (Anum + i + n - 1 as ::core::ffi::c_int)
                                        * (*ie2.offset(myid2 as isize)
                                            - *is2.offset(myid2 as isize)
                                            + 1 as ::core::ffi::c_int)
                                        - *is2.offset(myid2 as isize);
                                    'port_c_scope_15658: {
                                        k = kmin;
                                        while k <= kmax {
                                            'port_c_scope_15662: {
                                                *(*CGlobals::ReEVec_i1.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i1 + k) as isize)).r;
                                                *(*CGlobals::ImEVec_i1.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i1 + k) as isize)).i;
                                                *(*CGlobals::ReEVec_i2.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i2 + k) as isize)).r;
                                                *(*CGlobals::ImEVec_i2.offset(i as isize))
                                                    .offset(k as isize) =
                                                    (*EVec1.offset((i2 + k) as isize)).i;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_14784: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_14788: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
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
                                    'port_c_scope_14800: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < tnoB {
                                            'port_c_scope_15326: {
                                                j1 = (Bnum + j - 1 as ::core::ffi::c_int)
                                                    * (*ie2.offset(myid2 as isize)
                                                        - *is2.offset(myid2 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    - *is2.offset(myid2 as isize);
                                                j2 = (Bnum + j + n - 1 as ::core::ffi::c_int)
                                                    * (*ie2.offset(myid2 as isize)
                                                        - *is2.offset(myid2 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    - *is2.offset(myid2 as isize);
                                                'port_c_scope_15329: {
                                                    k = kmin;
                                                    while k <= kmax {
                                                        'port_c_scope_15333: {
                                                            *(*CGlobals::ReEVec_j1
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j1 + k) as isize))
                                                            .r;
                                                            *(*CGlobals::ImEVec_j1
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j1 + k) as isize))
                                                            .i;
                                                            *(*CGlobals::ReEVec_j2
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j2 + k) as isize))
                                                            .r;
                                                            *(*CGlobals::ImEVec_j2
                                                                .offset(j as isize))
                                                            .offset(k as isize) = (*EVec1
                                                                .offset((j2 + k) as isize))
                                                            .i;
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                    'port_c_scope_14801: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_14805: {
                                                'port_c_scope_14806: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_14810: {
                                                            d1 = 0.0f64;
                                                            d2 = 0.0f64;
                                                            d3 = 0.0f64;
                                                            d4 = 0.0f64;
                                                            d5 = 0.0f64;
                                                            d6 = 0.0f64;
                                                            'port_c_scope_14817: {
                                                                k = kmin;
                                                                while k <= kmax {
                                                                    'port_c_scope_14922: {
                                                                        ReA = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ReEVec_j1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            + *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ImEVec_j1
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ImA = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ImEVec_j1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            - *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ReEVec_j1
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ReB = *(*CGlobals::ReEVec_i2
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ReEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            + *(*CGlobals::ImEVec_i2.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ImEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ImB = *(*CGlobals::ReEVec_i2
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ImEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            - *(*CGlobals::ImEVec_i2.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ReEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ReC = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ReEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            + *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ImEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ImC = *(*CGlobals::ReEVec_i1
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*CGlobals::ImEVec_j2.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            - *(*CGlobals::ImEVec_i1.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*CGlobals::ReEVec_j2
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        d1 += *windowF
                                                                            .offset(k as isize)
                                                                            * ReA;
                                                                        d2 += *windowF
                                                                            .offset(k as isize)
                                                                            * ImA;
                                                                        d3 += *windowF
                                                                            .offset(k as isize)
                                                                            * ReB;
                                                                        d4 += *windowF
                                                                            .offset(k as isize)
                                                                            * ImB;
                                                                        d5 += *windowF
                                                                            .offset(k as isize)
                                                                            * ReC;
                                                                        d6 += *windowF
                                                                            .offset(k as isize)
                                                                            * ImC;
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            *rDM11.offset(p as isize) +=
                                                                co * d1 - si * d2;
                                                            *rDM22.offset(p as isize) +=
                                                                co * d3 - si * d4;
                                                            *rDM12.offset(p as isize) +=
                                                                co * d5 - si * d6;
                                                            *iDM12.offset(p as isize) +=
                                                                co * d6 + si * d5;
                                                            *iDM11.offset(p as isize) +=
                                                                co * d2 + si * d1;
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
    if store_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_14120: {
            MPI_Allreduce(
                MPI_IN_PLACE,
                rDM11 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                rDM22 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                rDM12 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                iDM11 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                iDM22 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                MPI_IN_PLACE,
                iDM12 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_14131: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_14158: {
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        ID = *CGlobals::G2ID.offset(GA_AN as isize);
                        'port_c_scope_14164: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_14168: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    if myid0 == ID {
                                        'port_c_scope_14175: {
                                            'port_c_scope_14211: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_14215: {
                                                        'port_c_scope_14216: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_14220: {
                                                                    *(*(*(*(*ParDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rDM11.offset(p as isize);
                                                                    *(*(*(*(*ParDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rDM22.offset(p as isize);
                                                                    *(*(*(*(*ParDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *rDM12.offset(p as isize);
                                                                    *(*(*(*(*ParDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *iDM12.offset(p as isize);
                                                                    *(*(*(*(*iParDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *iDM11.offset(p as isize);
                                                                    *(*(*(*(*iParDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) +=
                                                                        *iDM22.offset(p as isize);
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
                                        'port_c_scope_14176: {
                                            'port_c_scope_14177: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_14181: {
                                                        'port_c_scope_14182: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_14186: {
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
        }
    }
    free(windowF as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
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
        pub(super) static mut ompi_mpi_op_max: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_prod: ompi_predefined_op_t;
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
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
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
        pub(super) static mut BCR: ::core::ffi::c_double;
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
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut UvdW: ::core::ffi::c_double;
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
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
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
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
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
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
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
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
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
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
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
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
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
        pub(super) static mut T_switch: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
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
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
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
        pub(super) static mut Solver: ::core::ffi::c_int;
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
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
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
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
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
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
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
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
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
        pub(super) static mut Nmul: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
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
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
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
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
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
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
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
        pub(super) static mut TRAN_GL_Wgt: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Abs: *mut ::core::ffi::c_double;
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
    #[no_mangle]
    pub static mut ImEVec_i1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ReEVec_i1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ImEVec_i2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ReEVec_i2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ReEVec_j2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ImEVec_j1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ReEVec_j1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ImEVec_j2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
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
