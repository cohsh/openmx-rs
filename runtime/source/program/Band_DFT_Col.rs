// Original source: source/Band_DFT_Col.c.
// /**********************************************************************
//   Band_DFT_Col.c:
//
//      Band_DFT_Col.c is a subroutine to perform band calculations
//      based on a collinear DFT
//
//   Log of Band_DFT_Col.c:
//
//      22/Nov/2001  Released by T. Ozaki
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
    fn weight_CWF2(
        e: ::core::ffi::c_double,
        ChemP: ::core::ffi::c_double,
        in0: ::core::ffi::c_double,
        in1: ::core::ffi::c_double,
        out0: ::core::ffi::c_double,
        out1: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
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
pub unsafe extern "C" fn Band_DFT_Col(
    mut SCF_iter: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ParDM_flag: ::core::ffi::c_int,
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
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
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
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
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
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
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
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut be: [::core::ffi::c_double; 4] = [0.; 4];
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
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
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
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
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
    let mut fac: ::core::ffi::c_double = 0.;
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
    let mut ig1: ::core::ffi::c_int = 0;
    let mut jg1: ::core::ffi::c_int = 0;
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
    let mut tmparray: [::core::ffi::c_double; 3] = [0.; 3];
    let mut TmpEIGEN: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ReEVec0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ImEVec0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ReEVec1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ImEVec1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ABC: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Vs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Qs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut ParDM1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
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
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11037: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_29357: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    TZ = 0.0f64;
    'port_c_scope_11039: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_29323: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    lumos = 0.4f64 * (TZ - CGlobals::system_charge) / 2.0f64;
    if lumos < 50.0f64 {
        lumos = 100.0f64;
    }
    MaxN = ((TZ - CGlobals::system_charge) / 2 as ::core::ffi::c_int as ::core::ffi::c_double
        + lumos as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    if n < MaxN {
        MaxN = n;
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
    TmpEIGEN = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    ReEVec0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11049: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_29178: {
                let fresh0 = &raw mut *ReEVec0.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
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
    'port_c_scope_11051: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_29130: {
                let fresh1 = &raw mut *ImEVec0.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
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
    'port_c_scope_11053: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_29082: {
                let fresh2 = &raw mut *ReEVec1.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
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
    'port_c_scope_11055: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_29034: {
                let fresh3 = &raw mut *ImEVec1.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((MaxN + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    if ParDM_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_28973: {
            size_H1 = Get_OneD_HS_Col(
                0 as ::core::ffi::c_int,
                CntOLP,
                S1,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
            ParDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_28976: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    'port_c_scope_28980: {
                        *ParDM1.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
        }
    }
    if CGlobals::way_of_kpoint == 1 as ::core::ffi::c_int {
        'port_c_scope_27471: {
            'port_c_scope_28274: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_28917: {
                        'port_c_scope_28918: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_28922: {
                                    'port_c_scope_28923: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_28927: {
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
            'port_c_scope_28275: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_28757: {
                        'port_c_scope_28758: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_28762: {
                                    'port_c_scope_28763: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_28767: {
                                                if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_28770: {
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
                                                            'port_c_scope_28774: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_28775: {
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
            'port_c_scope_28277: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_28549: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = -0.5f64
                                + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64 * knum_i as ::core::ffi::c_double)
                                + Shift_K_Point;
                        }
                        'port_c_scope_28551: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_28555: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = -0.5f64
                                            + (2.0f64 * j as ::core::ffi::c_double + 1.0f64)
                                                / (2.0f64 * knum_j as ::core::ffi::c_double)
                                            - Shift_K_Point;
                                    }
                                    'port_c_scope_28557: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_28561: {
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
                                                    'port_c_scope_28565: {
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
                'port_c_scope_28280: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_28283: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_28471: {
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
                    'port_c_scope_28288: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_28391: {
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
                    'port_c_scope_28293: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_28309: {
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
    } else if CGlobals::way_of_kpoint == 2 as ::core::ffi::c_int {
        'port_c_scope_27474: {
            T_knum = CGlobals::num_non_eq_kpt;
            'port_c_scope_28202: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::num_non_eq_kpt {
                    'port_c_scope_28206: {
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
        'port_c_scope_27477: {
            'port_c_scope_27478: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_28146: {
                        'port_c_scope_28147: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_28151: {
                                    'port_c_scope_28152: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_28156: {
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
            'port_c_scope_27479: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_27910: {
                        'port_c_scope_27911: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_27915: {
                                    'port_c_scope_27916: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_27920: {
                                                if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_27923: {
                                                        if i == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * i == knum_i
                                                        {
                                                            'port_c_scope_28077: {
                                                                ii = i;
                                                            }
                                                        } else {
                                                            'port_c_scope_28078: {
                                                                ii = knum_i - i;
                                                            }
                                                        }
                                                        if j == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * j == knum_j
                                                        {
                                                            'port_c_scope_28050: {
                                                                ij = j;
                                                            }
                                                        } else {
                                                            'port_c_scope_28051: {
                                                                ij = knum_j - j;
                                                            }
                                                        }
                                                        if k == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * k == knum_k
                                                        {
                                                            'port_c_scope_28023: {
                                                                ik = k;
                                                            }
                                                        } else {
                                                            'port_c_scope_28024: {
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
                                                            'port_c_scope_27929: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_27930: {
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
            'port_c_scope_27481: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_27729: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = i as ::core::ffi::c_double / knum_i as ::core::ffi::c_double
                                + Shift_K_Point;
                        }
                        'port_c_scope_27731: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_27735: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = j as ::core::ffi::c_double
                                            / knum_j as ::core::ffi::c_double
                                            - Shift_K_Point;
                                    }
                                    'port_c_scope_27737: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_27741: {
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
                                                    'port_c_scope_27745: {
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
                'port_c_scope_27484: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_27487: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_27660: {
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
                    'port_c_scope_27492: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_27589: {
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
                    'port_c_scope_27497: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_27513: {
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
    'port_c_scope_11059: {
        k = 0 as ::core::ffi::c_int;
        while k < T_knum {
            'port_c_scope_27448: {
                sum_weights += *T_k_op.offset(k as isize) as ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    if numprocs1 < T_knum {
        'port_c_scope_27148: {
            parallel_mode = 0 as ::core::ffi::c_int;
            'port_c_scope_27225: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_27334: {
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
                        'port_c_scope_27340: {
                            k = S_knum;
                            while k <= E_knum {
                                'port_c_scope_27344: {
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
        'port_c_scope_27149: {
            parallel_mode = 1 as ::core::ffi::c_int;
            num_kloop0 = 1 as ::core::ffi::c_int;
            Num_Comm_World2 = T_knum;
            MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
            S_knum = myworld2;
            'port_c_scope_27156: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_27160: {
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
    if SpinP_switch == 1 as ::core::ffi::c_int
        && numprocs0 == 1 as ::core::ffi::c_int
        && all_knum == 1 as ::core::ffi::c_int
    {
        'port_c_scope_27102: {
            all_knum = 0 as ::core::ffi::c_int;
        }
    }
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_26311: {
            is1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs2 as size_t),
            ) as *mut ::core::ffi::c_int;
            ie1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs2 as size_t),
            ) as *mut ::core::ffi::c_int;
            is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs2 as size_t),
            ) as *mut ::core::ffi::c_int;
            ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs2 as size_t),
            ) as *mut ::core::ffi::c_int;
            Num_Snd_EV = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs2 as size_t),
            ) as *mut ::core::ffi::c_int;
            Num_Rcv_EV = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs2 as size_t),
            ) as *mut ::core::ffi::c_int;
            if numprocs2 <= n {
                'port_c_scope_26885: {
                    av_num = n as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
                    'port_c_scope_26953: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs2 {
                            'port_c_scope_26975: {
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
                'port_c_scope_26886: {
                    'port_c_scope_26887: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < n {
                            'port_c_scope_26921: {
                                *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                            }
                            ID += 1;
                        }
                    }
                    'port_c_scope_26888: {
                        ID = n;
                        while ID < numprocs2 {
                            'port_c_scope_26892: {
                                *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                *ie1.offset(ID as isize) = 0 as ::core::ffi::c_int;
                            }
                            ID += 1;
                        }
                    }
                }
            }
            if numprocs2 <= MaxN {
                'port_c_scope_26736: {
                    av_num = MaxN as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
                    'port_c_scope_26804: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs2 {
                            'port_c_scope_26826: {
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
                'port_c_scope_26737: {
                    'port_c_scope_26738: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < MaxN {
                            'port_c_scope_26772: {
                                *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                            }
                            ID += 1;
                        }
                    }
                    'port_c_scope_26739: {
                        ID = MaxN;
                        while ID < numprocs2 {
                            'port_c_scope_26743: {
                                *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                            }
                            ID += 1;
                        }
                    }
                }
            }
            'port_c_scope_26320: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs2 {
                    'port_c_scope_26710: {
                        *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                        *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_26321: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows {
                    'port_c_scope_26596: {
                        ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                            + i % CGlobals::nblk
                            + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows
                                * CGlobals::nblk
                            + 1 as ::core::ffi::c_int;
                        po = 0 as ::core::ffi::c_int;
                        'port_c_scope_26599: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs2 {
                                if *is2.offset(ID as isize) <= ig && ig <= *ie2.offset(ID as isize)
                                {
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
            'port_c_scope_26322: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs2 {
                    'port_c_scope_26469: {
                        IDS = (myid2 + ID) % numprocs2;
                        IDR = (myid2 - ID + numprocs2) % numprocs2;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_26474: {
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
                            'port_c_scope_26475: {
                                *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                            }
                        }
                    }
                    ID += 1;
                }
            }
            Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
            Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
            'port_c_scope_26325: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs2 {
                    'port_c_scope_26413: {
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
        }
    }
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_26027: {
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
            if all_knum == 1 as ::core::ffi::c_int {
                'port_c_scope_26033: {
                    PrintMemory(
                        b"Band_DFT_Col: is1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: ie1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: is2\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: ie2\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: Num_Rcv_EV\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: index_Snd_i\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(Max_Num_Snd_EV as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: index_Snd_j\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(Max_Num_Snd_EV as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: EVec_Snd\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(Max_Num_Snd_EV as usize)
                            .wrapping_mul(2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: index_Rcv_i\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(Max_Num_Rcv_EV as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: index_Rcv_j\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(Max_Num_Rcv_EV as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Band_DFT_Col: EVec_Rcv\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(Max_Num_Rcv_EV as usize)
                            .wrapping_mul(2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
        }
    }
    if numprocs0 == 1 as ::core::ffi::c_int && SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_25935: {
            'port_c_scope_25986: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_25990: {
                        *(*T_k_ID.offset(1 as ::core::ffi::c_int as isize)).offset(k as isize) =
                            *(*T_k_ID.offset(0 as ::core::ffi::c_int as isize)).offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    } else {
        'port_c_scope_25936: {
            'port_c_scope_25937: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_25941: {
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
    spin = myworld1;
    if SCF_iter == 1 as ::core::ffi::c_int || all_knum != 1 as ::core::ffi::c_int {
        'port_c_scope_25893: {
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
        }
    }
    loop {
        if SpinP_switch == 0 as ::core::ffi::c_int {
            'port_c_scope_23154: {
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
            'port_c_scope_23157: {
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
                    'port_c_scope_23188: {
                        'port_c_scope_23189: {
                            i = 0 as ::core::ffi::c_int;
                            while i < size_H1 {
                                'port_c_scope_23193: {
                                    *H1.offset(i as isize) = *CDM1.offset(i as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
        } else {
            'port_c_scope_23158: {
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
        dtime(&raw mut SiloopTime);
        'port_c_scope_11072: {
            kloop0 = 0 as ::core::ffi::c_int;
            while kloop0 < num_kloop0 {
                'port_c_scope_23317: {
                    kloop = S_knum + kloop0;
                    k1 = *T_KGrids1.offset(kloop as isize);
                    k2 = *T_KGrids2.offset(kloop as isize);
                    k3 = *T_KGrids3.offset(kloop as isize);
                    if SCF_iter == 1 as ::core::ffi::c_int || all_knum != 1 as ::core::ffi::c_int {
                        'port_c_scope_25779: {
                            'port_c_scope_25780: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows {
                                    'port_c_scope_25784: {
                                        'port_c_scope_25785: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_25789: {
                                                    *Cs.offset(
                                                        (j * CGlobals::na_rows + i) as isize,
                                                    ) = Complex(0.0f64, 0.0f64);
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
                    'port_c_scope_23323: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows {
                            'port_c_scope_25738: {
                                'port_c_scope_25739: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::na_cols {
                                        'port_c_scope_25743: {
                                            *Hs.offset((j * CGlobals::na_rows + i) as isize) =
                                                Complex(0.0f64, 0.0f64);
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_23325: {
                        AN = 1 as ::core::ffi::c_int;
                        while AN <= CGlobals::atomnum {
                            'port_c_scope_25187: {
                                GA_AN = *order_GA.offset(AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                Anum = *MP.offset(GA_AN as isize);
                                'port_c_scope_25192: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_25196: {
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
                                            'port_c_scope_25208: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_25212: {
                                                        ig = Anum + i;
                                                        brow = (ig - 1 as ::core::ffi::c_int)
                                                            / CGlobals::nblk;
                                                        prow = brow % CGlobals::np_rows;
                                                        'port_c_scope_25216: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_25220: {
                                                                    jg = Bnum + j;
                                                                    bcol = (jg
                                                                        - 1 as ::core::ffi::c_int)
                                                                        / CGlobals::nblk;
                                                                    pcol = bcol % CGlobals::np_cols;
                                                                    if CGlobals::my_prow == prow
                                                                        && CGlobals::my_pcol == pcol
                                                                    {
                                                                        'port_c_scope_25229: {
                                                                            il = (brow / CGlobals::np_rows + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                + 1 as ::core::ffi::c_int;
                                                                            jl = (bcol / CGlobals::np_cols + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                + 1 as ::core::ffi::c_int;
                                                                            if (CGlobals::my_prow + CGlobals::np_rows)
                                                                                % CGlobals::np_rows
                                                                                >= brow % CGlobals::np_rows
                                                                            {
                                                                                'port_c_scope_25405: {
                                                                                    if CGlobals::my_prow
                                                                                        == prow
                                                                                    {
                                                                                        'port_c_scope_25416: {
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
                                                                                'port_c_scope_25358: {
                                                                                    if CGlobals::my_pcol
                                                                                        == pcol
                                                                                    {
                                                                                        'port_c_scope_25369: {
                                                                                            jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    jl = jl - CGlobals::nblk;
                                                                                }
                                                                            }
                                                                            if SCF_iter == 1 as ::core::ffi::c_int
                                                                                || all_knum != 1 as ::core::ffi::c_int
                                                                            {
                                                                                'port_c_scope_25292: {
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
                                                                                }
                                                                            }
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
                    if parallel_mode == 0 as ::core::ffi::c_int
                        || (SCF_iter == 1 as ::core::ffi::c_int
                            || all_knum != 1 as ::core::ffi::c_int)
                    {
                        'port_c_scope_25017: {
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
                                'port_c_scope_25036: {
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
                                'port_c_scope_25039: {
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
                        }
                    }
                    if SCF_iter == 1 as ::core::ffi::c_int || all_knum != 1 as ::core::ffi::c_int {
                        'port_c_scope_24722: {
                            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                'port_c_scope_24931: {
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
                                    'port_c_scope_24933: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_24937: {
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
                            'port_c_scope_24724: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= n {
                                    'port_c_scope_24891: {
                                        if *ko.offset(l as isize) < 0.0f64 {
                                            *ko.offset(l as isize) = 1.0e-10f64;
                                        }
                                        *koS.offset(l as isize) = *ko.offset(l as isize);
                                    }
                                    l += 1;
                                }
                            }
                            'port_c_scope_24725: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= n {
                                    *ko.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                                    l += 1;
                                }
                            }
                            'port_c_scope_24726: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows {
                                    'port_c_scope_24730: {
                                        'port_c_scope_24731: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_24735: {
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
                        }
                    }
                    'port_c_scope_23331: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                            'port_c_scope_24684: {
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
                    'port_c_scope_23334: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows * CGlobals::na_cols {
                            'port_c_scope_24600: {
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
                        'port_c_scope_24397: {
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
                        'port_c_scope_24400: {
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
                    'port_c_scope_23347: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= MaxN {
                            'port_c_scope_24340: {
                                *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                                    .offset(l as isize) = *ko.offset(l as isize);
                            }
                            l += 1;
                        }
                    }
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                        && 0 as ::core::ffi::c_int <= kloop
                    {
                        'port_c_scope_24211: {
                            printf(
                                b" myid0=%2d spin=%2d kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                myid0,
                                spin,
                                kloop,
                                *T_KGrids1.offset(kloop as isize),
                                *T_KGrids2.offset(kloop as isize),
                                *T_KGrids3.offset(kloop as isize),
                            );
                            'port_c_scope_24213: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_24217: {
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
                    if all_knum == 1 as ::core::ffi::c_int {
                        'port_c_scope_23369: {
                            'port_c_scope_23370: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows * CGlobals::na_cols {
                                    'port_c_scope_24170: {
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
                            'port_c_scope_23373: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < numprocs2 {
                                    'port_c_scope_23377: {
                                        IDS = (myid2 + ID) % numprocs2;
                                        IDR = (myid2 - ID + numprocs2) % numprocs2;
                                        k = 0 as ::core::ffi::c_int;
                                        'port_c_scope_23381: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::na_rows {
                                                'port_c_scope_23891: {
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
                                                        'port_c_scope_23895: {
                                                            'port_c_scope_23896: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < CGlobals::na_cols {
                                                                    'port_c_scope_23900: {
                                                                        jg = CGlobals::np_cols * CGlobals::nblk * (j / CGlobals::nblk) + j % CGlobals::nblk
                                                                            + (CGlobals::np_cols + CGlobals::my_pcol) % CGlobals::np_cols * CGlobals::nblk
                                                                            + 1 as ::core::ffi::c_int;
                                                                        *index_Snd_i
                                                                            .offset(k as isize) =
                                                                            ig;
                                                                        *index_Snd_j
                                                                            .offset(k as isize) =
                                                                            jg;
                                                                        *EVec_Snd.offset(
                                                                            (2 as ::core::ffi::c_int
                                                                                * k)
                                                                                as isize,
                                                                        ) = (*Hs.offset(
                                                                            (j * CGlobals::na_rows
                                                                                + i)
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
                                            'port_c_scope_23497: {
                                                if *Num_Snd_EV.offset(IDS as isize)
                                                    != 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_23846: {
                                                        MPI_Isend(
                                                            index_Snd_i
                                                                as *const ::core::ffi::c_void,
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
                                                    'port_c_scope_23806: {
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
                                                    'port_c_scope_23789: {
                                                        MPI_Wait(&raw mut request, &raw mut stat);
                                                    }
                                                }
                                                if *Num_Snd_EV.offset(IDS as isize)
                                                    != 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_23749: {
                                                        MPI_Isend(
                                                            index_Snd_j
                                                                as *const ::core::ffi::c_void,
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
                                                    'port_c_scope_23708: {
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
                                                    'port_c_scope_23691: {
                                                        MPI_Wait(&raw mut request, &raw mut stat);
                                                    }
                                                }
                                                if *Num_Snd_EV.offset(IDS as isize)
                                                    != 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_23649: {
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
                                                    'port_c_scope_23607: {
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
                                                    'port_c_scope_23590: {
                                                        MPI_Wait(&raw mut request, &raw mut stat);
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_23498: {
                                                'port_c_scope_23499: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < *Num_Snd_EV.offset(IDS as isize) {
                                                        'port_c_scope_23503: {
                                                            *index_Rcv_i.offset(k as isize) =
                                                                *index_Snd_i.offset(k as isize);
                                                            *index_Rcv_j.offset(k as isize) =
                                                                *index_Snd_j.offset(k as isize);
                                                            *EVec_Rcv.offset(
                                                                (2 as ::core::ffi::c_int * k)
                                                                    as isize,
                                                            ) = *EVec_Snd.offset(
                                                                (2 as ::core::ffi::c_int * k)
                                                                    as isize,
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
                                        'port_c_scope_23383: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *Num_Rcv_EV.offset(IDR as isize) {
                                                'port_c_scope_23387: {
                                                    ig = *index_Rcv_i.offset(k as isize);
                                                    jg = *index_Rcv_j.offset(k as isize);
                                                    m = (jg - 1 as ::core::ffi::c_int)
                                                        * (*ie2.offset(myid2 as isize)
                                                            - *is2.offset(myid2 as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                        + ig
                                                        - *is2.offset(myid2 as isize);
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset(m as isize))
                                                    .r = *EVec_Rcv.offset(
                                                        (2 as ::core::ffi::c_int * k) as isize,
                                                    );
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
                        }
                    }
                }
                kloop0 += 1;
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
    'port_c_scope_11076: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_23059: {
                'port_c_scope_23060: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < T_knum {
                        'port_c_scope_23064: {
                            ID = *Comm_World_StartID1.offset(spin as isize)
                                + *(*T_k_ID.offset(spin as isize)).offset(kloop as isize);
                            MPI_Bcast(
                                (*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                MaxN + 1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        kloop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
        'port_c_scope_22291: {
            'port_c_scope_22773: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_22794: {
                        po = 0 as ::core::ffi::c_int;
                        loop_num = 0 as ::core::ffi::c_int;
                        ChemP_MAX = 20.0f64;
                        ChemP_MIN = -20.0f64;
                        loop {
                            'port_c_scope_22822: {
                                loop_num += 1;
                                CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                                Num_State = 0.0f64;
                                'port_c_scope_22835: {
                                    kloop = 0 as ::core::ffi::c_int;
                                    while kloop < T_knum {
                                        'port_c_scope_22902: {
                                            'port_c_scope_22903: {
                                                l = 1 as ::core::ffi::c_int;
                                                while l <= MaxN {
                                                    'port_c_scope_22907: {
                                                        x = (*(*(*EIGEN.offset(spin as isize))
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
                                                        FermiF = port_FermiFunc_scalar(
                                                            x, spin, l, &raw mut l, &raw mut x,
                                                        );
                                                        Num_State += FermiF
                                                            * *T_k_op.offset(kloop as isize)
                                                                as ::core::ffi::c_double;
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                        kloop += 1;
                                    }
                                }
                                if SpinP_switch == 0 as ::core::ffi::c_int {
                                    Num_State = 2.0f64 * Num_State / sum_weights;
                                } else {
                                    Num_State = Num_State / sum_weights;
                                }
                                Dnum = CGlobals::HOMO_XANES[spin as usize] as ::core::ffi::c_double
                                    - Num_State;
                                if 0.0f64 <= Dnum {
                                    ChemP_MIN = CGlobals::ChemP;
                                } else {
                                    ChemP_MAX = CGlobals::ChemP;
                                }
                                if fabs(Dnum) < 1.0e-12f64 {
                                    po = 1 as ::core::ffi::c_int;
                                }
                            }
                            if !(po == 0 as ::core::ffi::c_int
                                && loop_num < 1000 as ::core::ffi::c_int)
                            {
                                break;
                            }
                        }
                        CGlobals::ChemP_XANES[spin as usize] = CGlobals::ChemP;
                        CGlobals::Cluster_HOMO[spin as usize] = CGlobals::HOMO_XANES[spin as usize];
                    }
                    spin += 1;
                }
            }
            CGlobals::ChemP = 0.5f64
                * (CGlobals::ChemP_XANES[0 as ::core::ffi::c_int as usize]
                    + CGlobals::ChemP_XANES[1 as ::core::ffi::c_int as usize]);
        }
    } else {
        'port_c_scope_22292: {
            let mut Beta_trial1: ::core::ffi::c_double = 0.;
            Beta_trial1 = 1.0f64 / kB / (3000.0f64 / eV2Hartree);
            po = 0 as ::core::ffi::c_int;
            loop_num = 0 as ::core::ffi::c_int;
            ChemP_MAX = 20.0f64;
            ChemP_MIN = -20.0f64;
            loop {
                'port_c_scope_22535: {
                    loop_num += 1;
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    Num_State = 0.0f64;
                    'port_c_scope_22548: {
                        kloop = 0 as ::core::ffi::c_int;
                        while kloop < T_knum {
                            'port_c_scope_22613: {
                                'port_c_scope_22614: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= SpinP_switch {
                                        'port_c_scope_22618: {
                                            'port_c_scope_22619: {
                                                l = 1 as ::core::ffi::c_int;
                                                while l <= MaxN {
                                                    'port_c_scope_22623: {
                                                        x = (*(*(*EIGEN.offset(spin as isize))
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
                                                        FermiF = port_FermiFunc_scalar(
                                                            x, spin, l, &raw mut l, &raw mut x,
                                                        );
                                                        Num_State += FermiF
                                                            * *T_k_op.offset(kloop as isize)
                                                                as ::core::ffi::c_double;
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            kloop += 1;
                        }
                    }
                    if SpinP_switch == 0 as ::core::ffi::c_int {
                        Num_State = 2.0f64 * Num_State / sum_weights;
                    } else {
                        Num_State = Num_State / sum_weights;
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
                'port_c_scope_22306: {
                    loop_num += 1;
                    if loop_num != 1 as ::core::ffi::c_int {
                        'port_c_scope_22505: {
                            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                        }
                    }
                    Num_State = 0.0f64;
                    'port_c_scope_22320: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_22389: {
                                'port_c_scope_22390: {
                                    kloop = 0 as ::core::ffi::c_int;
                                    while kloop < T_knum {
                                        'port_c_scope_22394: {
                                            'port_c_scope_22395: {
                                                l = 1 as ::core::ffi::c_int;
                                                while l <= MaxN {
                                                    'port_c_scope_22399: {
                                                        x = (*(*(*EIGEN.offset(spin as isize))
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
                                                        FermiF = port_FermiFunc_scalar(
                                                            x, spin, l, &raw mut l, &raw mut x,
                                                        );
                                                        Num_State += FermiF
                                                            * *T_k_op.offset(kloop as isize)
                                                                as ::core::ffi::c_double;
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                        kloop += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    if SpinP_switch == 0 as ::core::ffi::c_int {
                        Num_State = 2.0f64 * Num_State / sum_weights;
                    } else {
                        Num_State = Num_State / sum_weights;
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
                }
                if !(po == 0 as ::core::ffi::c_int && loop_num < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }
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
    'port_c_scope_11082: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < T_knum {
            'port_c_scope_22086: {
                'port_c_scope_22087: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_22091: {
                            'port_c_scope_22092: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= MaxN {
                                    'port_c_scope_22096: {
                                        if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                                            x = (*(*(*EIGEN.offset(spin as isize))
                                                .offset(kloop as isize))
                                            .offset(l as isize)
                                                - CGlobals::ChemP_XANES[spin as usize])
                                                * CGlobals::Beta;
                                        } else {
                                            x = (*(*(*EIGEN.offset(spin as isize))
                                                .offset(kloop as isize))
                                            .offset(l as isize)
                                                - CGlobals::ChemP)
                                                * CGlobals::Beta;
                                        }
                                        if x <= -x_cut {
                                            x = -x_cut;
                                        }
                                        if x_cut <= x {
                                            x = x_cut;
                                        }
                                        FermiF = port_FermiFunc_scalar(x, spin, l, &raw mut l, &raw mut x);
                                        *Eele0.offset(spin as isize) += FermiF
                                            * *(*(*EIGEN.offset(spin as isize))
                                                .offset(kloop as isize))
                                            .offset(l as isize)
                                            * *T_k_op.offset(kloop as isize)
                                                as ::core::ffi::c_double;
                                    }
                                    l += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            kloop += 1;
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_22025: {
            *Eele0.offset(0 as ::core::ffi::c_int as isize) =
                *Eele0.offset(0 as ::core::ffi::c_int as isize) / sum_weights;
            *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                *Eele0.offset(0 as ::core::ffi::c_int as isize);
        }
    } else {
        'port_c_scope_22026: {
            *Eele0.offset(0 as ::core::ffi::c_int as isize) =
                *Eele0.offset(0 as ::core::ffi::c_int as isize) / sum_weights;
            *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                *Eele0.offset(1 as ::core::ffi::c_int as isize) / sum_weights;
        }
    }
    CGlobals::Uele = *Eele0.offset(0 as ::core::ffi::c_int as isize)
        + *Eele0.offset(1 as ::core::ffi::c_int as isize);
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_21986: {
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
        'port_c_scope_18326: {
            if ParDM_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_20265: {
                    spin = myworld1;
                    kloop = S_knum;
                    Calculate_ParDM_AK1(
                        myworld1,
                        myworld2,
                        numprocs0,
                        myid0,
                        myid1,
                        myid2,
                        size_H1,
                        spin,
                        kloop,
                        CGlobals::ChemP,
                        T_k_op,
                        T_KGrids1,
                        T_KGrids2,
                        T_KGrids3,
                        H1,
                        is2,
                        ie2,
                        MP,
                        EIGEN,
                        EVec1,
                        CDM1,
                        ReEVec0,
                        ImEVec0,
                        ReEVec1,
                        ImEVec1,
                        MPI_CommWD1,
                        Comm_World_StartID1,
                    );
                }
            }
            'port_c_scope_18329: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    'port_c_scope_20239: {
                        *CDM1.offset(i as isize) = 0.0f64;
                        *EDM1.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            spin = myworld1;
            kloop = S_knum;
            k1 = *T_KGrids1.offset(kloop as isize);
            k2 = *T_KGrids2.offset(kloop as isize);
            k3 = *T_KGrids3.offset(kloop as isize);
            kw = *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
            po = 0 as ::core::ffi::c_int;
            kmin = *is2.offset(myid2 as isize);
            kmax = *ie2.offset(myid2 as isize);
            'port_c_scope_18339: {
                k = *is2.offset(myid2 as isize);
                while k <= *ie2.offset(myid2 as isize) {
                    'port_c_scope_19960: {
                        eig = *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                            .offset(k as isize);
                        if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                            x = (eig - CGlobals::ChemP_XANES[spin as usize]) * CGlobals::Beta;
                        } else {
                            x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                        }
                        if x <= -x_cut {
                            x = -x_cut;
                        }
                        if x_cut <= x {
                            x = x_cut;
                        }
                        FermiF = port_FermiFunc_scalar(x, spin, k, &raw mut k, &raw mut x);
                        tmp1 = sqrt(kw * FermiF);
                        'port_c_scope_19967: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_19992: {
                                    i = (i1 - 1 as ::core::ffi::c_int)
                                        * (*ie2.offset(myid2 as isize)
                                            - *is2.offset(myid2 as isize)
                                            + 1 as ::core::ffi::c_int)
                                        + k
                                        - *is2.offset(myid2 as isize);
                                    (*(*EVec1.offset(spin as isize)).offset(i as isize)).r *= tmp1;
                                    (*(*EVec1.offset(spin as isize)).offset(i as isize)).i *= tmp1;
                                }
                                i1 += 1;
                            }
                        }
                        if FermiF < FermiEps && po == 0 as ::core::ffi::c_int {
                            'port_c_scope_19970: {
                                kmax = k;
                                po = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_18341: {
                k = 1 as ::core::ffi::c_int;
                while k <= MaxN {
                    'port_c_scope_19905: {
                        *TmpEIGEN.offset(k as isize) = *(*(*EIGEN.offset(spin as isize))
                            .offset(kloop as isize))
                        .offset(k as isize);
                    }
                    k += 1;
                }
            }
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_18343: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_19264: {
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_19268: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tnoA {
                                'port_c_scope_19759: {
                                    i1 = (Anum + i - 1 as ::core::ffi::c_int)
                                        * (*ie2.offset(myid2 as isize)
                                            - *is2.offset(myid2 as isize)
                                            + 1 as ::core::ffi::c_int)
                                        - *is2.offset(myid2 as isize);
                                    'port_c_scope_19761: {
                                        k = kmin;
                                        while k <= kmax {
                                            'port_c_scope_19765: {
                                                *(*ReEVec0.offset(i as isize)).offset(k as isize) =
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset((i1 + k) as isize))
                                                    .r;
                                                *(*ImEVec0.offset(i as isize)).offset(k as isize) =
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset((i1 + k) as isize))
                                                    .i;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_19269: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_19273: {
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
                                    'port_c_scope_19285: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < tnoB {
                                            'port_c_scope_19510: {
                                                j1 = (Bnum + j - 1 as ::core::ffi::c_int)
                                                    * (*ie2.offset(myid2 as isize)
                                                        - *is2.offset(myid2 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    - *is2.offset(myid2 as isize);
                                                'port_c_scope_19512: {
                                                    k = kmin;
                                                    while k <= kmax {
                                                        'port_c_scope_19516: {
                                                            *(*ReEVec1.offset(j as isize))
                                                                .offset(k as isize) = (*(*EVec1
                                                                .offset(spin as isize))
                                                            .offset((j1 + k) as isize))
                                                            .r;
                                                            *(*ImEVec1.offset(j as isize))
                                                                .offset(k as isize) = (*(*EVec1
                                                                .offset(spin as isize))
                                                            .offset((j1 + k) as isize))
                                                            .i;
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                    'port_c_scope_19286: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_19290: {
                                                'port_c_scope_19291: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_19295: {
                                                            d1 = 0.0f64;
                                                            d2 = 0.0f64;
                                                            d3 = 0.0f64;
                                                            d4 = 0.0f64;
                                                            'port_c_scope_19300: {
                                                                k = kmin;
                                                                while k <= kmax {
                                                                    'port_c_scope_19343: {
                                                                        ReA = *(*ReEVec0
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*ReEVec1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            + *(*ImEVec0.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*ImEVec1
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        ImA = *(*ReEVec0
                                                                            .offset(i as isize))
                                                                        .offset(k as isize)
                                                                            * *(*ImEVec1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                            - *(*ImEVec0.offset(
                                                                                i as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * *(*ReEVec1
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(k as isize);
                                                                        d1 += ReA;
                                                                        d2 += ImA;
                                                                        d3 += ReA
                                                                            * *TmpEIGEN
                                                                                .offset(k as isize);
                                                                        d4 += ImA
                                                                            * *TmpEIGEN
                                                                                .offset(k as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            *CDM1.offset(p as isize) +=
                                                                co * d1 - si * d2;
                                                            *EDM1.offset(p as isize) +=
                                                                co * d3 - si * d4;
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
                CDM1 as *const ::core::ffi::c_void,
                H1 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            'port_c_scope_18346: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    *CDM1.offset(i as isize) = *H1.offset(i as isize);
                    i += 1;
                }
            }
            MPI_Allreduce(
                EDM1 as *const ::core::ffi::c_void,
                H1 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            'port_c_scope_18348: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    *EDM1.offset(i as isize) = *H1.offset(i as isize);
                    i += 1;
                }
            }
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_18351: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_18869: {
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        ID = *CGlobals::G2ID.offset(GA_AN as isize);
                        'port_c_scope_18875: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_18879: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    if myid0 == ID {
                                        'port_c_scope_18886: {
                                            'port_c_scope_18917: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_18921: {
                                                        'port_c_scope_18922: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_18926: {
                                                                    *(*(*(*(*CDM.offset(
                                                                        spin as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *CDM1.offset(p as isize);
                                                                    *(*(*(*(*EDM.offset(
                                                                        spin as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *EDM1.offset(p as isize);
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
                                        'port_c_scope_18887: {
                                            'port_c_scope_18888: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_18892: {
                                                        'port_c_scope_18893: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_18897: {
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
            if (1 as ::core::ffi::c_int) < numprocs0 && SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_18374: {
                    if myworld1 == 0 as ::core::ffi::c_int {
                        'port_c_scope_18823: {
                            spin = 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_18824: {
                            spin = 0 as ::core::ffi::c_int;
                        }
                    }
                    'port_c_scope_18376: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= 1 as ::core::ffi::c_int {
                            'port_c_scope_18623: {
                                IDS = *Comm_World_StartID1
                                    .offset((i % 2 as ::core::ffi::c_int) as isize);
                                IDR = *Comm_World_StartID1.offset(
                                    ((i + 1 as ::core::ffi::c_int) % 2 as ::core::ffi::c_int)
                                        as isize,
                                );
                                if myid0 == IDS {
                                    'port_c_scope_18760: {
                                        MPI_Isend(
                                            CDM1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if myid0 == IDR {
                                    'port_c_scope_18727: {
                                        MPI_Recv(
                                            H1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                    }
                                }
                                if myid0 == IDS {
                                    'port_c_scope_18713: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                                if myid0 == IDS {
                                    'port_c_scope_18680: {
                                        MPI_Isend(
                                            EDM1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if myid0 == IDR {
                                    'port_c_scope_18647: {
                                        MPI_Recv(
                                            S1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                    }
                                }
                                if myid0 == IDS {
                                    'port_c_scope_18633: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    MPI_Bcast(
                        H1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        0 as ::core::ffi::c_int,
                        *MPI_CommWD1.offset(myworld1 as isize),
                    );
                    MPI_Bcast(
                        S1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        0 as ::core::ffi::c_int,
                        *MPI_CommWD1.offset(myworld1 as isize),
                    );
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_18380: {
                        GA_AN = 1 as ::core::ffi::c_int;
                        while GA_AN <= CGlobals::atomnum {
                            'port_c_scope_18384: {
                                MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_18388: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_18392: {
                                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            'port_c_scope_18396: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_18400: {
                                                        'port_c_scope_18401: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_18405: {
                                                                    if 1 as ::core::ffi::c_int
                                                                        <= MA_AN
                                                                        && MA_AN
                                                                            <= CGlobals::Matomnum
                                                                    {
                                                                        'port_c_scope_18411: {
                                                                            *(*(*(*(*CDM.offset(spin as isize)).offset(MA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) = *H1.offset(k as isize);
                                                                            *(*(*(*(*EDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) = *S1.offset(k as isize);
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
                            GA_AN += 1;
                        }
                    }
                }
            }
        }
    }
    dtime(&raw mut EiloopTime);
    if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_18277: {
            printf(
                b"<Band_DFT>  Eigen, time=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                EiloopTime - SiloopTime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut SiloopTime);
    if all_knum != 1 as ::core::ffi::c_int {
        'port_c_scope_12855: {
            spin = myworld1;
            loop {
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
                if SpinP_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_18126: {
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
                    'port_c_scope_18129: {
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
                            'port_c_scope_18160: {
                                'port_c_scope_18161: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < size_H1 {
                                        'port_c_scope_18165: {
                                            *H1.offset(i as isize) = *CDM1.offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_18130: {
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
                'port_c_scope_12859: {
                    i = 0 as ::core::ffi::c_int;
                    while i < size_H1 {
                        'port_c_scope_18100: {
                            *CDM1.offset(i as isize) = 0.0f64;
                            *EDM1.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_12860: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_17869: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_17874: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_17878: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        Bnum = *MP.offset(GB_AN as isize);
                                        'port_c_scope_17883: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_17887: {
                                                    'port_c_scope_17888: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_17892: {
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = 0.0f64;
                                                                *(*(*(*(*EDM
                                                                    .offset(spin as isize))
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
                'port_c_scope_12861: {
                    kloop0 = 0 as ::core::ffi::c_int;
                    while kloop0 < num_kloop0 {
                        'port_c_scope_14126: {
                            kloop = kloop0 + S_knum;
                            k1 = *T_KGrids1.offset(kloop as isize);
                            k2 = *T_KGrids2.offset(kloop as isize);
                            k3 = *T_KGrids3.offset(kloop as isize);
                            'port_c_scope_14131: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows {
                                    'port_c_scope_17760: {
                                        'port_c_scope_17761: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_17765: {
                                                    *Cs.offset(
                                                        (j * CGlobals::na_rows + i) as isize,
                                                    ) = Complex(0.0f64, 0.0f64);
                                                    *Hs.offset(
                                                        (j * CGlobals::na_rows + i) as isize,
                                                    ) = Complex(0.0f64, 0.0f64);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            k = 0 as ::core::ffi::c_int;
                            'port_c_scope_14133: {
                                AN = 1 as ::core::ffi::c_int;
                                while AN <= CGlobals::atomnum {
                                    'port_c_scope_17200: {
                                        GA_AN = *order_GA.offset(AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_17205: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_17209: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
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
                                                    'port_c_scope_17221: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_17225: {
                                                                ig = Anum + i;
                                                                brow = (ig
                                                                    - 1 as ::core::ffi::c_int)
                                                                    / CGlobals::nblk;
                                                                prow = brow % CGlobals::np_rows;
                                                                'port_c_scope_17229: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_17233: {
                                                                            jg = Bnum + j;
                                                                            bcol = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk;
                                                                            pcol = bcol
                                                                                % CGlobals::np_cols;
                                                                            if CGlobals::my_prow
                                                                                == prow
                                                                                && CGlobals::my_pcol
                                                                                    == pcol
                                                                            {
                                                                                'port_c_scope_17242: {
                                                                                    il = (brow / CGlobals::np_rows + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    jl = (bcol / CGlobals::np_cols + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    if (CGlobals::my_prow + CGlobals::np_rows) % CGlobals::np_rows >= brow % CGlobals::np_rows {
                                                                                        'port_c_scope_17422: {
                                                                                            if CGlobals::my_prow == prow {
                                                                                                'port_c_scope_17433: {
                                                                                                    il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                }
                                                                                            }
                                                                                            il = il - CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    if (CGlobals::my_pcol + CGlobals::np_cols) % CGlobals::np_cols >= bcol % CGlobals::np_cols {
                                                                                        'port_c_scope_17373: {
                                                                                            if CGlobals::my_pcol == pcol {
                                                                                                'port_c_scope_17384: {
                                                                                                    jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                }
                                                                                            }
                                                                                            jl = jl - CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    if SCF_iter == 1 as ::core::ffi::c_int
                                                                                        || all_knum != 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_17307: {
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
                                                                                        }
                                                                                    }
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
                                'port_c_scope_17064: {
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
                                'port_c_scope_17067: {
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
                                'port_c_scope_16976: {
                                    printf(
                                        b" myid0=%2d kloop %2d  k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        myid0,
                                        kloop,
                                        *T_KGrids1.offset(kloop as isize),
                                        *T_KGrids2.offset(kloop as isize),
                                        *T_KGrids3.offset(kloop as isize),
                                    );
                                    'port_c_scope_16978: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_16982: {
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
                            'port_c_scope_14144: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= n {
                                    'port_c_scope_16936: {
                                        if *ko.offset(l as isize) < 0.0f64 {
                                            *ko.offset(l as isize) = 1.0e-10f64;
                                        }
                                        *koS.offset(l as isize) = *ko.offset(l as isize);
                                    }
                                    l += 1;
                                }
                            }
                            'port_c_scope_14145: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= n {
                                    *ko.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                                    l += 1;
                                }
                            }
                            'port_c_scope_14146: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows {
                                    'port_c_scope_16773: {
                                        'port_c_scope_16774: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_16778: {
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
                            'port_c_scope_14147: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                                    'port_c_scope_16738: {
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
                            'port_c_scope_14150: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows * CGlobals::na_cols {
                                    'port_c_scope_16654: {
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
                                'port_c_scope_16431: {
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
                                'port_c_scope_16434: {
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
                            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                                && 0 as ::core::ffi::c_int <= kloop
                            {
                                'port_c_scope_16336: {
                                    printf(
                                        b"  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        kloop,
                                        *T_KGrids1.offset(kloop as isize),
                                        *T_KGrids2.offset(kloop as isize),
                                        *T_KGrids3.offset(kloop as isize),
                                    );
                                    'port_c_scope_16338: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_16342: {
                                                printf(
                                                    b"  Eigenvalues of Kohn-Sham(DM) spin=%2d i1=%2d %15.12f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    spin,
                                                    i1,
                                                    *ko.offset(i1 as isize),
                                                );
                                            }
                                            i1 += 1;
                                        }
                                    }
                                }
                            }
                            'port_c_scope_14163: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows * CGlobals::na_cols {
                                    'port_c_scope_16305: {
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
                            k = 0 as ::core::ffi::c_int;
                            'port_c_scope_14167: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::na_cols {
                                    'port_c_scope_16124: {
                                        'port_c_scope_16125: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::na_rows {
                                                'port_c_scope_16129: {
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset(k as isize))
                                                    .r = (*Hs.offset(
                                                        (j * CGlobals::na_rows + i) as isize,
                                                    ))
                                                    .r;
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset(k as isize))
                                                    .i = (*Hs.offset(
                                                        (j * CGlobals::na_rows + i) as isize,
                                                    ))
                                                    .i;
                                                    k += 1;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            if ParDM_flag == 1 as ::core::ffi::c_int {
                                'port_c_scope_15125: {
                                    Calculate_ParDM_NonAK1(
                                        spin, kloop, MaxN, MP, T_k_op, T_KGrids1, T_KGrids2,
                                        T_KGrids3, EIGEN, EVec1, ParDM1, ReEVec0, ImEVec0, ReEVec1,
                                        ImEVec1,
                                    );
                                }
                            }
                            kw = *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            po = 0 as ::core::ffi::c_int;
                            kmin = 1 as ::core::ffi::c_int;
                            kmax = MaxN;
                            'port_c_scope_14175: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= MaxN {
                                    'port_c_scope_14889: {
                                        eig = *(*(*EIGEN.offset(spin as isize))
                                            .offset(kloop as isize))
                                        .offset(k as isize);
                                        if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                                            x = (eig - CGlobals::ChemP_XANES[spin as usize])
                                                * CGlobals::Beta;
                                        } else {
                                            x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                                        }
                                        if x <= -x_cut {
                                            x = -x_cut;
                                        }
                                        if x_cut <= x {
                                            x = x_cut;
                                        }
                                        FermiF = port_FermiFunc_scalar(x, spin, k, &raw mut k, &raw mut x);
                                        tmp1 = sqrt(kw * FermiF);
                                        'port_c_scope_14896: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= n {
                                                'port_c_scope_14926: {
                                                    i = (i1 - 1 as ::core::ffi::c_int) * n + k
                                                        - 1 as ::core::ffi::c_int;
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .r *= tmp1;
                                                    (*(*EVec1.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .i *= tmp1;
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        if FermiF < FermiEps && po == 0 as ::core::ffi::c_int {
                                            'port_c_scope_14899: {
                                                kmax = k;
                                                po = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            'port_c_scope_14177: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= MaxN {
                                    'port_c_scope_14834: {
                                        *TmpEIGEN.offset(k as isize) = *(*(*EIGEN
                                            .offset(spin as isize))
                                        .offset(kloop as isize))
                                        .offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                            p = 0 as ::core::ffi::c_int;
                            'port_c_scope_14179: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_14216: {
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_14220: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_14707: {
                                                    i1 = (Anum + i - 1 as ::core::ffi::c_int) * n
                                                        - 1 as ::core::ffi::c_int;
                                                    'port_c_scope_14709: {
                                                        k = 1 as ::core::ffi::c_int;
                                                        while k <= MaxN {
                                                            'port_c_scope_14713: {
                                                                *(*ReEVec0.offset(i as isize))
                                                                    .offset(k as isize) =
                                                                    (*(*EVec1
                                                                        .offset(spin as isize))
                                                                    .offset((i1 + k) as isize))
                                                                    .r;
                                                                *(*ImEVec0.offset(i as isize))
                                                                    .offset(k as isize) =
                                                                    (*(*EVec1
                                                                        .offset(spin as isize))
                                                                    .offset((i1 + k) as isize))
                                                                    .i;
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_14221: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_14225: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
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
                                                    'port_c_scope_14237: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_14470: {
                                                                j1 = (Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * n
                                                                    - 1 as ::core::ffi::c_int;
                                                                'port_c_scope_14472: {
                                                                    k = 1 as ::core::ffi::c_int;
                                                                    while k <= MaxN {
                                                                        'port_c_scope_14476: {
                                                                            *(*ReEVec1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize) =
                                                                                (*(*EVec1.offset(
                                                                                    spin as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (j1 + k)
                                                                                        as isize,
                                                                                ))
                                                                                .r;
                                                                            *(*ImEVec1.offset(
                                                                                j as isize,
                                                                            ))
                                                                            .offset(k as isize) =
                                                                                (*(*EVec1.offset(
                                                                                    spin as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (j1 + k)
                                                                                        as isize,
                                                                                ))
                                                                                .i;
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    'port_c_scope_14238: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_14242: {
                                                                'port_c_scope_14243: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_14247: {
                                                                            d1 = 0.0f64;
                                                                            d2 = 0.0f64;
                                                                            d3 = 0.0f64;
                                                                            d4 = 0.0f64;
                                                                            'port_c_scope_14252: {
                                                                                k = 1 as ::core::ffi::c_int;
                                                                                while k <= MaxN {
                                                                                    'port_c_scope_14302: {
                                                                                        ReA = *(*ReEVec0.offset(i as isize)).offset(k as isize)
                                                                                            * *(*ReEVec1.offset(j as isize)).offset(k as isize)
                                                                                            + *(*ImEVec0.offset(i as isize)).offset(k as isize)
                                                                                                * *(*ImEVec1.offset(j as isize)).offset(k as isize);
                                                                                        ImA = *(*ReEVec0.offset(i as isize)).offset(k as isize)
                                                                                            * *(*ImEVec1.offset(j as isize)).offset(k as isize)
                                                                                            - *(*ImEVec0.offset(i as isize)).offset(k as isize)
                                                                                                * *(*ReEVec1.offset(j as isize)).offset(k as isize);
                                                                                        d1 += ReA;
                                                                                        d2 += ImA;
                                                                                        d3 += ReA * *TmpEIGEN.offset(k as isize);
                                                                                        d4 += ImA * *TmpEIGEN.offset(k as isize);
                                                                                    }
                                                                                    k += 1;
                                                                                }
                                                                            }
                                                                            *CDM1.offset(
                                                                                p as isize,
                                                                            ) += co * d1 - si * d2;
                                                                            *EDM1.offset(
                                                                                p as isize,
                                                                            ) += co * d3 - si * d4;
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
                        kloop0 += 1;
                    }
                }
                MPI_Allreduce(
                    CDM1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    H1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    size_H1,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    *MPI_CommWD1.offset(myworld1 as isize),
                );
                MPI_Allreduce(
                    EDM1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    S1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    size_H1,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    *MPI_CommWD1.offset(myworld1 as isize),
                );
                if ParDM_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_14004: {
                        MPI_Allreduce(
                            MPI_IN_PLACE,
                            ParDM1 as *mut ::core::ffi::c_void,
                            size_H1,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                as MPI_Op,
                            *MPI_CommWD1.offset(myworld1 as isize),
                        );
                    }
                }
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_12867: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= CGlobals::atomnum {
                        'port_c_scope_13747: {
                            MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            ID = *CGlobals::G2ID.offset(GA_AN as isize);
                            'port_c_scope_13752: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_13756: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        if myid0 == ID {
                                            'port_c_scope_13762: {
                                                'port_c_scope_13793: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_13797: {
                                                            'port_c_scope_13798: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_13802: {
                                                                        *(*(*(*(*CDM.offset(spin as isize)).offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *H1.offset(k as isize);
                                                                        *(*(*(*(*EDM.offset(spin as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *S1.offset(k as isize);
                                                                        if ParDM_flag == 1 as ::core::ffi::c_int {
                                                                            *(*(*(*(*CGlobals::ParDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) = *ParDM1.offset(k as isize);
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
                                        } else {
                                            'port_c_scope_13763: {
                                                'port_c_scope_13764: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_13768: {
                                                            'port_c_scope_13769: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_13773: {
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
                                        }
                                    }
                                    LB_AN += 1;
                                }
                            }
                        }
                        GA_AN += 1;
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
            if (1 as ::core::ffi::c_int) < numprocs0 && SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_13215: {
                    if myworld1 == 0 as ::core::ffi::c_int {
                        'port_c_scope_13664: {
                            spin = 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_13665: {
                            spin = 0 as ::core::ffi::c_int;
                        }
                    }
                    'port_c_scope_13217: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= 1 as ::core::ffi::c_int {
                            'port_c_scope_13464: {
                                IDS = *Comm_World_StartID1
                                    .offset((i % 2 as ::core::ffi::c_int) as isize);
                                IDR = *Comm_World_StartID1.offset(
                                    ((i + 1 as ::core::ffi::c_int) % 2 as ::core::ffi::c_int)
                                        as isize,
                                );
                                if myid0 == IDS {
                                    'port_c_scope_13601: {
                                        MPI_Isend(
                                            H1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if myid0 == IDR {
                                    'port_c_scope_13568: {
                                        MPI_Recv(
                                            CDM1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                    }
                                }
                                if myid0 == IDS {
                                    'port_c_scope_13554: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                                if myid0 == IDS {
                                    'port_c_scope_13521: {
                                        MPI_Isend(
                                            S1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if myid0 == IDR {
                                    'port_c_scope_13488: {
                                        MPI_Recv(
                                            EDM1.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                    }
                                }
                                if myid0 == IDS {
                                    'port_c_scope_13474: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    MPI_Bcast(
                        CDM1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        0 as ::core::ffi::c_int,
                        *MPI_CommWD1.offset(myworld1 as isize),
                    );
                    MPI_Bcast(
                        EDM1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        0 as ::core::ffi::c_int,
                        *MPI_CommWD1.offset(myworld1 as isize),
                    );
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_13221: {
                        GA_AN = 1 as ::core::ffi::c_int;
                        while GA_AN <= CGlobals::atomnum {
                            'port_c_scope_13225: {
                                MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_13229: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_13233: {
                                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            'port_c_scope_13237: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_13241: {
                                                        'port_c_scope_13242: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_13246: {
                                                                    if 1 as ::core::ffi::c_int
                                                                        <= MA_AN
                                                                        && MA_AN
                                                                            <= CGlobals::Matomnum
                                                                    {
                                                                        'port_c_scope_13252: {
                                                                            *(*(*(*(*CDM.offset(spin as isize)).offset(MA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) = *CDM1.offset(k as isize);
                                                                            *(*(*(*(*EDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) = *EDM1.offset(k as isize);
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
                            GA_AN += 1;
                        }
                    }
                }
            }
            if (1 as ::core::ffi::c_int) < numprocs0
                && SpinP_switch == 1 as ::core::ffi::c_int
                && ParDM_flag == 1 as ::core::ffi::c_int
            {
                'port_c_scope_12873: {
                    if myworld1 == 0 as ::core::ffi::c_int {
                        'port_c_scope_13187: {
                            spin = 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_13188: {
                            spin = 0 as ::core::ffi::c_int;
                        }
                    }
                    'port_c_scope_12875: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= 1 as ::core::ffi::c_int {
                            'port_c_scope_13067: {
                                IDS = *Comm_World_StartID1
                                    .offset((i % 2 as ::core::ffi::c_int) as isize);
                                IDR = *Comm_World_StartID1.offset(
                                    ((i + 1 as ::core::ffi::c_int) % 2 as ::core::ffi::c_int)
                                        as isize,
                                );
                                if myid0 == IDS {
                                    'port_c_scope_13126: {
                                        MPI_Isend(
                                            ParDM1 as *const ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if myid0 == IDR {
                                    'port_c_scope_13092: {
                                        MPI_Recv(
                                            H1 as *mut ::core::ffi::c_void,
                                            size_H1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                    }
                                }
                                if myid0 == IDS {
                                    'port_c_scope_13074: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    MPI_Bcast(
                        H1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        0 as ::core::ffi::c_int,
                        *MPI_CommWD1.offset(myworld1 as isize),
                    );
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_12878: {
                        GA_AN = 1 as ::core::ffi::c_int;
                        while GA_AN <= CGlobals::atomnum {
                            'port_c_scope_12882: {
                                MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_12886: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_12890: {
                                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            'port_c_scope_12894: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_12898: {
                                                        'port_c_scope_12899: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_12903: {
                                                                    if 1 as ::core::ffi::c_int
                                                                        <= MA_AN
                                                                        && MA_AN
                                                                            <= CGlobals::Matomnum
                                                                    {
                                                                        'port_c_scope_12909: {
                                                                            *(*(*(*(*CGlobals::ParDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) = *H1.offset(k as isize);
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
                            GA_AN += 1;
                        }
                    }
                }
            }
        }
    }
    dtime(&raw mut EiloopTime);
    if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_12820: {
            printf(
                b"<Band_DFT>  DM, time=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                EiloopTime - SiloopTime,
            );
            fflush(CGlobals::stdout);
        }
    }
    dum = 1.0f64 / sum_weights;
    'port_c_scope_11097: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_12463: {
                'port_c_scope_12464: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_12468: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_12473: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_12477: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        Bnum = *MP.offset(GB_AN as isize);
                                        'port_c_scope_12482: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_12486: {
                                                    'port_c_scope_12487: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_12491: {
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *(*(*(*(*CDM
                                                                        .offset(spin as isize))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        * dum;
                                                                *(*(*(*(*EDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *(*(*(*(*EDM
                                                                        .offset(spin as isize))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        * dum;
                                                                *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *(*(*(*(*(*CGlobals::iDM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        * dum;
                                                                if ParDM_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_12497: {
                                                                        *(*(*(*(*CGlobals::ParDM.offset(spin as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*(*(*CGlobals::ParDM.offset(spin as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) * dum;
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
                                    LB_AN += 1;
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
    My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_11100: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_12263: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_12267: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_12271: {
                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize)).offset(j as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            'port_c_scope_12275: {
                                k = 0 as ::core::ffi::c_int;
                                while k < tnoA {
                                    'port_c_scope_12279: {
                                        'port_c_scope_12280: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l < tnoB {
                                                'port_c_scope_12284: {
                                                    'port_c_scope_12285: {
                                                        spin = 0 as ::core::ffi::c_int;
                                                        while spin <= SpinP_switch {
                                                            'port_c_scope_12289: {
                                                                My_Eele1[spin as usize] +=
                                                                    *(*(*(*(*CDM
                                                                        .offset(spin as isize))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                        * *(*(*(*(*nh.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(MA_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize);
                                                            }
                                                            spin += 1;
                                                        }
                                                    }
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_11102: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_12203: {
                MPI_Allreduce(
                    (&raw mut My_Eele1 as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    Eele1.offset(spin as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_12185: {
            *Eele1.offset(1 as ::core::ffi::c_int as isize) =
                *Eele1.offset(0 as ::core::ffi::c_int as isize);
        }
    }
    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
        'port_c_scope_12142: {
            printf(
                b"Eele00=%15.12f Eele01=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Eele0.offset(0 as ::core::ffi::c_int as isize),
                *Eele0.offset(1 as ::core::ffi::c_int as isize),
            );
            printf(
                b"Eele10=%15.12f Eele11=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Eele1.offset(0 as ::core::ffi::c_int as isize),
                *Eele1.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    if myid0 == Host_ID {
        'port_c_scope_11769: {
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
                'port_c_scope_11774: {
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
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"           Eigenvalues (Hartree) of SCF KS-eq.           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"***********************************************************\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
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
                        b"   Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"              Up-spin           Down-spin\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_11801: {
                        kloop = 0 as ::core::ffi::c_int;
                        while kloop < T_knum {
                            'port_c_scope_11811: {
                                k1 = *T_KGrids1.offset(kloop as isize);
                                k2 = *T_KGrids2.offset(kloop as isize);
                                k3 = *T_KGrids3.offset(kloop as isize);
                                if (0 as ::core::ffi::c_int) < *T_k_op.offset(kloop as isize) {
                                    'port_c_scope_11817: {
                                        fprintf(
                                            fp_EV,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"   kloop=%i\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            kloop,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"   k1=%10.5f k2=%10.5f k3=%10.5f\n\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            k1,
                                            k2,
                                            k3,
                                        );
                                        'port_c_scope_11821: {
                                            l = 1 as ::core::ffi::c_int;
                                            while l <= MaxN {
                                                'port_c_scope_11825: {
                                                    if SpinP_switch == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_11828: {
                                                            fprintf(
                                                                fp_EV,
                                                                b"%5d  %18.14f %18.14f\n\0"
                                                                    as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                l,
                                                                *(*(*EIGEN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(kloop as isize))
                                                                .offset(l as isize),
                                                                *(*(*EIGEN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(kloop as isize))
                                                                .offset(l as isize),
                                                            );
                                                        }
                                                    } else if SpinP_switch
                                                        == 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_11831: {
                                                            fprintf(
                                                                fp_EV,
                                                                b"%5d  %18.14f %18.14f\n\0"
                                                                    as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                l,
                                                                *(*(*EIGEN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(kloop as isize))
                                                                .offset(l as isize),
                                                                *(*(*EIGEN.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(kloop as isize))
                                                                .offset(l as isize),
                                                            );
                                                        }
                                                    }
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
                'port_c_scope_11775: {
                    printf(
                        b"Failure of saving the EV file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV);
                }
            }
        }
    }
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_11667: {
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
        }
    }
    free(SP_Atoms as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(TmpEIGEN as *mut ::core::ffi::c_void);
    'port_c_scope_11111: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11615: {
                free(*ReEVec0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ReEVec0 as *mut ::core::ffi::c_void);
    'port_c_scope_11113: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11582: {
                free(*ImEVec0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ImEVec0 as *mut ::core::ffi::c_void);
    'port_c_scope_11115: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11549: {
                free(*ReEVec1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ReEVec1 as *mut ::core::ffi::c_void);
    'port_c_scope_11117: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11515: {
                free(*ImEVec1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ImEVec1 as *mut ::core::ffi::c_void);
    if ParDM_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_11492: {
            free(ParDM1 as *mut ::core::ffi::c_void);
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
#[no_mangle]
pub unsafe extern "C" fn Calculate_ParDM_AK1(
    mut myworld1: ::core::ffi::c_int,
    mut myworld2: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut myid0: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut myid2: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut spin: ::core::ffi::c_int,
    mut kloop: ::core::ffi::c_int,
    mut ChemP: ::core::ffi::c_double,
    mut T_k_op: *mut ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut H1: *mut ::core::ffi::c_double,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut dcomplex,
    mut CDM1: *mut ::core::ffi::c_double,
    mut ReEVec0: *mut *mut ::core::ffi::c_double,
    mut ImEVec0: *mut *mut ::core::ffi::c_double,
    mut ReEVec1: *mut *mut ::core::ffi::c_double,
    mut ImEVec1: *mut *mut ::core::ffi::c_double,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
) {
    let mut n: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut kw: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut ReA: ::core::ffi::c_double = 0.;
    let mut ImA: ::core::ffi::c_double = 0.;
    let mut windowF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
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
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_20368: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_21910: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    windowF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    kmin = *is2.offset(myid2 as isize);
    kmax = *ie2.offset(myid2 as isize);
    'port_c_scope_20372: {
        i = 0 as ::core::ffi::c_int;
        while i < size_H1 {
            'port_c_scope_21859: {
                *CDM1.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    kw = *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
    'port_c_scope_20374: {
        k = kmin;
        while k <= kmax {
            'port_c_scope_21644: {
                if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_21647: {
                        let mut in0: ::core::ffi::c_double = 0.;
                        let mut in1: ::core::ffi::c_double = 0.;
                        let mut out0: ::core::ffi::c_double = 0.;
                        let mut out1: ::core::ffi::c_double = 0.;
                        out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
                        in0 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize];
                        in1 = CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize];
                        out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
                        e = *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                            .offset(k as isize);
                        *windowF.offset(k as isize) = weight_CWF2(e, ChemP, in0, in1, out0, out1);
                    }
                } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_21650: {
                        e = *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                            .offset(k as isize);
                        b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
                        b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
                        e0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize]
                            + ChemP;
                        e1 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize]
                            + ChemP;
                        *windowF.offset(k as isize) = 1.0f64 / (exp(b0 * (e0 - e)) + 1.0f64)
                            * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                            + CGlobals::CWF_disentangling_smearing_bound;
                    }
                }
            }
            k += 1;
        }
    }
    k1 = *T_KGrids1.offset(kloop as isize);
    k2 = *T_KGrids2.offset(kloop as isize);
    k3 = *T_KGrids3.offset(kloop as isize);
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_20379: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_20993: {
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_20997: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_21473: {
                            i1 = (Anum + i - 1 as ::core::ffi::c_int)
                                * (*ie2.offset(myid2 as isize) - *is2.offset(myid2 as isize)
                                    + 1 as ::core::ffi::c_int)
                                - *is2.offset(myid2 as isize);
                            'port_c_scope_21475: {
                                k = kmin;
                                while k <= kmax {
                                    'port_c_scope_21479: {
                                        *(*ReEVec0.offset(i as isize)).offset(k as isize) =
                                            (*(*EVec1.offset(spin as isize))
                                                .offset((i1 + k) as isize))
                                            .r;
                                        *(*ImEVec0.offset(i as isize)).offset(k as isize) =
                                            (*(*EVec1.offset(spin as isize))
                                                .offset((i1 + k) as isize))
                                            .i;
                                    }
                                    k += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_20998: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_21002: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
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
                            'port_c_scope_21014: {
                                j = 0 as ::core::ffi::c_int;
                                while j < tnoB {
                                    'port_c_scope_21216: {
                                        j1 = (Bnum + j - 1 as ::core::ffi::c_int)
                                            * (*ie2.offset(myid2 as isize)
                                                - *is2.offset(myid2 as isize)
                                                + 1 as ::core::ffi::c_int)
                                            - *is2.offset(myid2 as isize);
                                        'port_c_scope_21218: {
                                            k = kmin;
                                            while k <= kmax {
                                                'port_c_scope_21222: {
                                                    *(*ReEVec1.offset(j as isize))
                                                        .offset(k as isize) = (*(*EVec1
                                                        .offset(spin as isize))
                                                    .offset((j1 + k) as isize))
                                                    .r;
                                                    *(*ImEVec1.offset(j as isize))
                                                        .offset(k as isize) = (*(*EVec1
                                                        .offset(spin as isize))
                                                    .offset((j1 + k) as isize))
                                                    .i;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_21015: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_21019: {
                                        'port_c_scope_21020: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_21024: {
                                                    d1 = 0.0f64;
                                                    d2 = 0.0f64;
                                                    'port_c_scope_21027: {
                                                        k = kmin;
                                                        while k <= kmax {
                                                            'port_c_scope_21061: {
                                                                ReA = *(*ReEVec0
                                                                    .offset(i as isize))
                                                                .offset(k as isize)
                                                                    * *(*ReEVec1
                                                                        .offset(j as isize))
                                                                    .offset(k as isize)
                                                                    + *(*ImEVec0
                                                                        .offset(i as isize))
                                                                    .offset(k as isize)
                                                                        * *(*ImEVec1
                                                                            .offset(j as isize))
                                                                        .offset(k as isize);
                                                                ImA = *(*ReEVec0
                                                                    .offset(i as isize))
                                                                .offset(k as isize)
                                                                    * *(*ImEVec1
                                                                        .offset(j as isize))
                                                                    .offset(k as isize)
                                                                    - *(*ImEVec0
                                                                        .offset(i as isize))
                                                                    .offset(k as isize)
                                                                        * *(*ReEVec1
                                                                            .offset(j as isize))
                                                                        .offset(k as isize);
                                                                d1 += ReA
                                                                    * *windowF.offset(k as isize);
                                                                d2 += ImA
                                                                    * *windowF.offset(k as isize);
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                    *CDM1.offset(p as isize) +=
                                                        kw * (co * d1 - si * d2);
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
        MPI_IN_PLACE,
        CDM1 as *mut ::core::ffi::c_void,
        size_H1,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        *MPI_CommWD1.offset(myworld1 as isize),
    );
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_20382: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_20745: {
                MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                ID = *CGlobals::G2ID.offset(GA_AN as isize);
                'port_c_scope_20751: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_20755: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            if myid0 == ID {
                                'port_c_scope_20762: {
                                    'port_c_scope_20794: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_20798: {
                                                'port_c_scope_20799: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_20803: {
                                                            *(*(*(*(*CGlobals::ParDM
                                                                .offset(spin as isize))
                                                            .offset(MA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *CDM1.offset(p as isize);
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
                                'port_c_scope_20763: {
                                    'port_c_scope_20764: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_20768: {
                                                'port_c_scope_20769: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_20773: {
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
    if (1 as ::core::ffi::c_int) < numprocs0 && CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_20393: {
            if myworld1 == 0 as ::core::ffi::c_int {
                'port_c_scope_20721: {
                    spin = 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_20722: {
                    spin = 0 as ::core::ffi::c_int;
                }
            }
            'port_c_scope_20395: {
                i = 0 as ::core::ffi::c_int;
                while i <= 1 as ::core::ffi::c_int {
                    'port_c_scope_20598: {
                        IDS = *Comm_World_StartID1.offset((i % 2 as ::core::ffi::c_int) as isize);
                        IDR = *Comm_World_StartID1.offset(
                            ((i + 1 as ::core::ffi::c_int) % 2 as ::core::ffi::c_int) as isize,
                        );
                        if myid0 == IDS {
                            'port_c_scope_20658: {
                                MPI_Isend(
                                    CDM1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size_H1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if myid0 == IDR {
                            'port_c_scope_20622: {
                                MPI_Recv(
                                    H1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size_H1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if myid0 == IDS {
                            'port_c_scope_20605: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                    }
                    i += 1;
                }
            }
            MPI_Bcast(
                H1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_20398: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_20402: {
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_20406: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_20410: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    'port_c_scope_20414: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_20418: {
                                                'port_c_scope_20419: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_20423: {
                                                            if 1 as ::core::ffi::c_int <= MA_AN
                                                                && MA_AN <= CGlobals::Matomnum
                                                            {
                                                                'port_c_scope_20430: {
                                                                    *(*(*(*(*CGlobals::ParDM
                                                                        .offset(
                                                                            spin as isize,
                                                                        ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *H1.offset(k as isize);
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
                    GA_AN += 1;
                }
            }
        }
    }
    free(windowF as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Calculate_ParDM_NonAK1(
    mut spin: ::core::ffi::c_int,
    mut kloop: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut T_k_op: *mut ::core::ffi::c_int,
    mut T_KGrids1: *mut ::core::ffi::c_double,
    mut T_KGrids2: *mut ::core::ffi::c_double,
    mut T_KGrids3: *mut ::core::ffi::c_double,
    mut EIGEN: *mut *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut dcomplex,
    mut ParDM1: *mut ::core::ffi::c_double,
    mut ReEVec0: *mut *mut ::core::ffi::c_double,
    mut ImEVec0: *mut *mut ::core::ffi::c_double,
    mut ReEVec1: *mut *mut ::core::ffi::c_double,
    mut ImEVec1: *mut *mut ::core::ffi::c_double,
) {
    let mut p: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut kw: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut windowF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ReA: ::core::ffi::c_double = 0.;
    let mut ImA: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut eig: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_15186: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16079: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    windowF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    kw = *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
    kmin = 1 as ::core::ffi::c_int;
    kmax = MaxN;
    k1 = *T_KGrids1.offset(kloop as isize);
    k2 = *T_KGrids2.offset(kloop as isize);
    k3 = *T_KGrids3.offset(kloop as isize);
    'port_c_scope_15194: {
        k = kmin;
        while k <= kmax {
            'port_c_scope_15806: {
                if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_15809: {
                        let mut in0: ::core::ffi::c_double = 0.;
                        let mut in1: ::core::ffi::c_double = 0.;
                        let mut out0: ::core::ffi::c_double = 0.;
                        let mut out1: ::core::ffi::c_double = 0.;
                        out0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize];
                        in0 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize];
                        in1 = CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize];
                        out1 = CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize];
                        e = *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                            .offset(k as isize);
                        *windowF.offset(k as isize) =
                            weight_CWF2(e, CGlobals::ChemP, in0, in1, out0, out1);
                    }
                } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_15812: {
                        e = *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                            .offset(k as isize);
                        b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
                        b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
                        e0 = CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize]
                            + CGlobals::ChemP;
                        e1 = CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize]
                            + CGlobals::ChemP;
                        *windowF.offset(k as isize) = 1.0f64 / (exp(b0 * (e0 - e)) + 1.0f64)
                            * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                            + CGlobals::CWF_disentangling_smearing_bound;
                    }
                }
            }
            k += 1;
        }
    }
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_15196: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_15208: {
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_15212: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_15677: {
                            i1 = (Anum + i - 1 as ::core::ffi::c_int) * n - 1 as ::core::ffi::c_int;
                            'port_c_scope_15679: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= MaxN {
                                    'port_c_scope_15683: {
                                        *(*ReEVec0.offset(i as isize)).offset(k as isize) =
                                            (*(*EVec1.offset(spin as isize))
                                                .offset((i1 + k) as isize))
                                            .r;
                                        *(*ImEVec0.offset(i as isize)).offset(k as isize) =
                                            (*(*EVec1.offset(spin as isize))
                                                .offset((i1 + k) as isize))
                                            .i;
                                    }
                                    k += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_15213: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_15217: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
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
                            'port_c_scope_15229: {
                                j = 0 as ::core::ffi::c_int;
                                while j < tnoB {
                                    'port_c_scope_15434: {
                                        j1 = (Bnum + j - 1 as ::core::ffi::c_int) * n
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_15436: {
                                            k = 1 as ::core::ffi::c_int;
                                            while k <= MaxN {
                                                'port_c_scope_15440: {
                                                    *(*ReEVec1.offset(j as isize))
                                                        .offset(k as isize) = (*(*EVec1
                                                        .offset(spin as isize))
                                                    .offset((j1 + k) as isize))
                                                    .r;
                                                    *(*ImEVec1.offset(j as isize))
                                                        .offset(k as isize) = (*(*EVec1
                                                        .offset(spin as isize))
                                                    .offset((j1 + k) as isize))
                                                    .i;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_15230: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_15234: {
                                        'port_c_scope_15235: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_15239: {
                                                    d1 = 0.0f64;
                                                    d2 = 0.0f64;
                                                    'port_c_scope_15242: {
                                                        k = 1 as ::core::ffi::c_int;
                                                        while k <= MaxN {
                                                            'port_c_scope_15277: {
                                                                ReA = *(*ReEVec0
                                                                    .offset(i as isize))
                                                                .offset(k as isize)
                                                                    * *(*ReEVec1
                                                                        .offset(j as isize))
                                                                    .offset(k as isize)
                                                                    + *(*ImEVec0
                                                                        .offset(i as isize))
                                                                    .offset(k as isize)
                                                                        * *(*ImEVec1
                                                                            .offset(j as isize))
                                                                        .offset(k as isize);
                                                                ImA = *(*ReEVec0
                                                                    .offset(i as isize))
                                                                .offset(k as isize)
                                                                    * *(*ImEVec1
                                                                        .offset(j as isize))
                                                                    .offset(k as isize)
                                                                    - *(*ImEVec0
                                                                        .offset(i as isize))
                                                                    .offset(k as isize)
                                                                        * *(*ReEVec1
                                                                            .offset(j as isize))
                                                                        .offset(k as isize);
                                                                d1 += ReA
                                                                    * *windowF.offset(k as isize);
                                                                d2 += ImA
                                                                    * *windowF.offset(k as isize);
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                    *ParDM1.offset(p as isize) +=
                                                        kw * (co * d1 - si * d2);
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
    free(windowF as *mut ::core::ffi::c_void);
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
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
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
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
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
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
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
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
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
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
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
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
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
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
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
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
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
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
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
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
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
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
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
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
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
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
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
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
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
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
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
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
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
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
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
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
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
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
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
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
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
