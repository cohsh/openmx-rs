// Original source: source/Electric_Polarization_BandCol.c.
// /**********************************************************************
//   Electric_Polarization_BandCol.c:
//
//    Electric_Polarization_BandCol.c is a subroutine to calculate polarization
//    using the Analytic Berry Connection (ABC) formula for the occupied space
//    in the collinear band calculation.
//
//   Log of Electric_Polarization_BandCol.c:
//
//     10/April/2025  Released by T. Ozaki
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
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn Get_Grid_XYZ(GN: ::core::ffi::c_int, xyz: *mut ::core::ffi::c_double);
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    fn Set_BLACS_variables(
        MPI_Curret_Comm_WD: MPI_Comm,
        numprocs: ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        nrows: ::core::ffi::c_int,
        ncols: ::core::ffi::c_int,
        np_rows: *mut ::core::ffi::c_int,
        np_cols: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        my_prow: *mut ::core::ffi::c_int,
        my_pcol: *mut ::core::ffi::c_int,
        na_rows: *mut ::core::ffi::c_int,
        na_cols: *mut ::core::ffi::c_int,
        bhandle2: *mut ::core::ffi::c_int,
        ictxt2: *mut ::core::ffi::c_int,
        na_rows_max: *mut ::core::ffi::c_int,
        na_cols_max: *mut ::core::ffi::c_int,
        desc: *mut ::core::ffi::c_int,
    );
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn pzgemr2d_(
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        A: *mut dcomplex,
        ia: *mut ::core::ffi::c_int,
        ja: *mut ::core::ffi::c_int,
        desca: *mut ::core::ffi::c_int,
        B: *mut dcomplex,
        ib: *mut ::core::ffi::c_int,
        jb: *mut ::core::ffi::c_int,
        descb: *mut ::core::ffi::c_int,
        ictxt: *mut ::core::ffi::c_int,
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
    fn Cfree_blacs_system_handle(ISysCtxt: ::core::ffi::c_int);
    fn Cblacs_gridexit(context: ::core::ffi::c_int);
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
pub const AU2Debye: ::core::ffi::c_double = 2.54174776f64;
pub const Shift_K_Point: ::core::ffi::c_double = 1.0e-12f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Electric_Polarization_BandCol(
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
    let mut tmparray: [::core::ffi::c_double; 3] = [0.; 3];
    let mut ABC: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Vs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Qs: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut VDMs_ABC: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut DMs: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut VDMs: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EPol: [[::core::ffi::c_double; 3]; 2] = [[0.; 3]; 2];
    let mut CPol: [::core::ffi::c_double; 3] = [0.; 3];
    let mut EPol_BG: [::core::ffi::c_double; 3] = [0.; 3];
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
    'port_c_scope_11293: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_28467: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    TZ = 0.0f64;
    'port_c_scope_11295: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_28433: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    MaxN = n;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    if CGlobals::way_of_kpoint == 1 as ::core::ffi::c_int {
        'port_c_scope_26892: {
            'port_c_scope_27695: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_28338: {
                        'port_c_scope_28339: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_28343: {
                                    'port_c_scope_28344: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_28348: {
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
            'port_c_scope_27696: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_28178: {
                        'port_c_scope_28179: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_28183: {
                                    'port_c_scope_28184: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_28188: {
                                                if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_28191: {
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
                                                            'port_c_scope_28195: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_28196: {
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
            'port_c_scope_27698: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_27970: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = -0.5f64
                                + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64 * knum_i as ::core::ffi::c_double)
                                + Shift_K_Point;
                        }
                        'port_c_scope_27972: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_27976: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = -0.5f64
                                            + (2.0f64 * j as ::core::ffi::c_double + 1.0f64)
                                                / (2.0f64 * knum_j as ::core::ffi::c_double)
                                            - Shift_K_Point;
                                    }
                                    'port_c_scope_27978: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_27982: {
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
                                                    'port_c_scope_27986: {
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
                'port_c_scope_27701: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_27704: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_27892: {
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
                    'port_c_scope_27709: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_27812: {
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
                    'port_c_scope_27714: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_27730: {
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
        'port_c_scope_26895: {
            T_knum = CGlobals::num_non_eq_kpt;
            'port_c_scope_27623: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::num_non_eq_kpt {
                    'port_c_scope_27627: {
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
        'port_c_scope_26898: {
            'port_c_scope_26899: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_27567: {
                        'port_c_scope_27568: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_27572: {
                                    'port_c_scope_27573: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_27577: {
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
            'port_c_scope_26900: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_27331: {
                        'port_c_scope_27332: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_27336: {
                                    'port_c_scope_27337: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_27341: {
                                                if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_27344: {
                                                        if i == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * i == knum_i
                                                        {
                                                            'port_c_scope_27498: {
                                                                ii = i;
                                                            }
                                                        } else {
                                                            'port_c_scope_27499: {
                                                                ii = knum_i - i;
                                                            }
                                                        }
                                                        if j == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * j == knum_j
                                                        {
                                                            'port_c_scope_27471: {
                                                                ij = j;
                                                            }
                                                        } else {
                                                            'port_c_scope_27472: {
                                                                ij = knum_j - j;
                                                            }
                                                        }
                                                        if k == 0 as ::core::ffi::c_int
                                                            || 2 as ::core::ffi::c_int * k == knum_k
                                                        {
                                                            'port_c_scope_27444: {
                                                                ik = k;
                                                            }
                                                        } else {
                                                            'port_c_scope_27445: {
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
                                                            'port_c_scope_27350: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_27351: {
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
            'port_c_scope_26902: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_27150: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            k1 = 0.0f64;
                        } else {
                            k1 = i as ::core::ffi::c_double / knum_i as ::core::ffi::c_double
                                + Shift_K_Point;
                        }
                        'port_c_scope_27152: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_27156: {
                                    if knum_j == 1 as ::core::ffi::c_int {
                                        k2 = 0.0f64;
                                    } else {
                                        k2 = j as ::core::ffi::c_double
                                            / knum_j as ::core::ffi::c_double
                                            - Shift_K_Point;
                                    }
                                    'port_c_scope_27158: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_27162: {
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
                                                    'port_c_scope_27166: {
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
                'port_c_scope_26905: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    fflush(CGlobals::stdout);
                    'port_c_scope_26908: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            'port_c_scope_27081: {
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
                    'port_c_scope_26913: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            'port_c_scope_27010: {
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
                    'port_c_scope_26918: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            'port_c_scope_26934: {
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
    ABC = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11302: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_26830: {
                let fresh0 = &raw mut *ABC.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_26832: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_26836: {
                            *(*ABC.offset(spin as isize)).offset(i as isize) =
                                Complex(0.0f64, 0.0f64);
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    Vs = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::na_rows_max as size_t)
            .wrapping_mul(CGlobals::na_cols_max as size_t),
    ) as *mut dcomplex;
    Qs = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::na_rows_max as size_t)
            .wrapping_mul(CGlobals::na_cols_max as size_t),
    ) as *mut dcomplex;
    DMs = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11306: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_26731: {
                let fresh1 = &raw mut *DMs.offset(spin as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::na_rows_max as size_t)
                        .wrapping_mul(CGlobals::na_cols_max as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_26733: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                        'port_c_scope_26737: {
                            *(*DMs.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    VDMs = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::na_rows_max as size_t)
            .wrapping_mul(CGlobals::na_cols_max as size_t),
    ) as *mut ::core::ffi::c_double;
    VDMs_ABC = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_11309: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_26670: {
                let fresh2 = &raw mut *VDMs_ABC.offset(spin as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::na_rows_max as size_t)
                        .wrapping_mul(CGlobals::na_cols_max as size_t),
                ) as *mut dcomplex;
            }
            spin += 1;
        }
    }
    sum_weights = 0.0f64;
    'port_c_scope_11311: {
        k = 0 as ::core::ffi::c_int;
        while k < T_knum {
            'port_c_scope_26645: {
                sum_weights += *T_k_op.offset(k as isize) as ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    if numprocs1 < T_knum {
        'port_c_scope_26346: {
            parallel_mode = 0 as ::core::ffi::c_int;
            'port_c_scope_26422: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_26531: {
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
                        'port_c_scope_26537: {
                            k = S_knum;
                            while k <= E_knum {
                                'port_c_scope_26541: {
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
        'port_c_scope_26347: {
            parallel_mode = 1 as ::core::ffi::c_int;
            num_kloop0 = 1 as ::core::ffi::c_int;
            Num_Comm_World2 = T_knum;
            MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
            S_knum = myworld2;
            'port_c_scope_26354: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_26358: {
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
        'port_c_scope_26300: {
            all_knum = 0 as ::core::ffi::c_int;
        }
    }
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_26241: {
            PrintMemory(
                b"Electric_Polarization_BandCol: My_NZeros\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Electric_Polarization_BandCol: SP_NZeros\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Electric_Polarization_BandCol: SP_Atoms\0" as *const u8
                    as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    if numprocs0 == 1 as ::core::ffi::c_int && SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_26148: {
            'port_c_scope_26200: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_26204: {
                        *(*T_k_ID.offset(1 as ::core::ffi::c_int as isize)).offset(k as isize) =
                            *(*T_k_ID.offset(0 as ::core::ffi::c_int as isize)).offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    } else {
        'port_c_scope_26149: {
            'port_c_scope_26150: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_26154: {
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
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_26066: {
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *CDM.offset(0 as ::core::ffi::c_int as isize),
                S1,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
        }
    } else {
        'port_c_scope_26067: {
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *CDM.offset(0 as ::core::ffi::c_int as isize),
                S1,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *CDM.offset(1 as ::core::ffi::c_int as isize),
                H1,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
        }
    }
    loop {
        k = 0 as ::core::ffi::c_int;
        'port_c_scope_11320: {
            AN = 1 as ::core::ffi::c_int;
            while AN <= CGlobals::atomnum {
                'port_c_scope_25573: {
                    GA_AN = *order_GA.offset(AN as isize);
                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    Anum = *MP.offset(GA_AN as isize);
                    'port_c_scope_25578: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                            'port_c_scope_25582: {
                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                    .offset(LB_AN as isize);
                                Rn =
                                    *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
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
                                'port_c_scope_25594: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tnoA {
                                        'port_c_scope_25598: {
                                            ig = Anum + i;
                                            brow = (ig - 1 as ::core::ffi::c_int) / CGlobals::nblk;
                                            prow = brow % CGlobals::np_rows;
                                            'port_c_scope_25602: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < tnoB {
                                                    'port_c_scope_25606: {
                                                        jg = Bnum + j;
                                                        bcol = (jg - 1 as ::core::ffi::c_int)
                                                            / CGlobals::nblk;
                                                        pcol = bcol % CGlobals::np_cols;
                                                        if Rn == 0 as ::core::ffi::c_int
                                                            && CGlobals::my_prow == prow
                                                            && CGlobals::my_pcol == pcol
                                                        {
                                                            'port_c_scope_25615: {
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
                                                                    'port_c_scope_25733: {
                                                                        if CGlobals::my_prow == prow
                                                                        {
                                                                            'port_c_scope_25744: {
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
                                                                    'port_c_scope_25686: {
                                                                        if CGlobals::my_pcol == pcol
                                                                        {
                                                                            'port_c_scope_25697: {
                                                                                jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                            }
                                                                        }
                                                                        jl = jl - CGlobals::nblk;
                                                                    }
                                                                }
                                                                if spin == 0 as ::core::ffi::c_int {
                                                                    'port_c_scope_25622: {
                                                                        *(*DMs.offset(spin as isize))
                                                                            .offset(
                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ) = -*S1.offset(k as isize);
                                                                    }
                                                                } else {
                                                                    'port_c_scope_25623: {
                                                                        *(*DMs.offset(spin as isize))
                                                                            .offset(
                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ) = -*H1.offset(k as isize);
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
            'port_c_scope_25406: {
                solve_evp_real_(
                    &raw mut n,
                    &raw mut n,
                    *DMs.offset(spin as isize),
                    &raw mut CGlobals::na_rows,
                    ko.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
                    VDMs,
                    &raw mut CGlobals::na_rows,
                    &raw mut CGlobals::nblk,
                    &raw mut mpi_comm_rows_int,
                    &raw mut mpi_comm_cols_int,
                );
            }
        } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
            'port_c_scope_25409: {
                let mut mpiworld: ::core::ffi::c_int = 0;
                mpiworld = MPI_Comm_c2f(*MPI_CommWD2.offset(myworld2 as isize));
                elpa_solve_evp_real_2stage_double_impl_(
                    &raw mut n,
                    &raw mut n,
                    *DMs.offset(spin as isize),
                    &raw mut CGlobals::na_rows,
                    ko.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
                    VDMs,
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
        'port_c_scope_11328: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_cols * CGlobals::na_rows {
                'port_c_scope_25352: {
                    (*(*VDMs_ABC.offset(spin as isize)).offset(i as isize)).r =
                        *VDMs.offset(i as isize);
                    (*(*VDMs_ABC.offset(spin as isize)).offset(i as isize)).i = 0.0f64;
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
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_25234: {
            if 1.0e-6f64
                < fabs(
                    2.0f64
                        * CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_double
                        - (TZ - CGlobals::system_charge),
                )
            {
                'port_c_scope_25285: {
                    CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize] =
                        (0.50f64 * (TZ - CGlobals::system_charge) + 1.0e-7f64)
                            as ::core::ffi::c_int;
                }
            }
        }
    } else {
        'port_c_scope_25235: {
            if 1.0e-6f64
                < fabs(
                    (CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                        + CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_double
                        - (TZ - CGlobals::system_charge),
                )
            {
                'port_c_scope_25238: {
                    CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize] = (TZ
                        - CGlobals::system_charge
                        - CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                            as ::core::ffi::c_double)
                        as ::core::ffi::c_int;
                }
            }
        }
    }
    'port_c_scope_11331: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_24957: {
                n1 = CGlobals::Cluster_HOMO[spin as usize];
                n2 = CGlobals::Cluster_HOMO[spin as usize];
                Set_BLACS_variables(
                    *MPI_CommWD2.offset(myworld2 as isize),
                    numprocs2,
                    myid2,
                    n1,
                    n2,
                    (&raw mut CGlobals::np_rows11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::np_cols11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::nblk11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::my_prow11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::my_pcol11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_rows11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_cols11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::bhandle11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::ictxt11 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_rows_max11 as *mut ::core::ffi::c_int)
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_cols_max11 as *mut ::core::ffi::c_int)
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9])
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                );
                n1 = CGlobals::Cluster_HOMO[spin as usize];
                n2 = n - CGlobals::Cluster_HOMO[spin as usize];
                Set_BLACS_variables(
                    *MPI_CommWD2.offset(myworld2 as isize),
                    numprocs2,
                    myid2,
                    n1,
                    n2,
                    (&raw mut CGlobals::np_rows12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::np_cols12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::nblk12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::my_prow12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::my_pcol12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_rows12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_cols12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::bhandle12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::ictxt12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_rows_max12 as *mut ::core::ffi::c_int)
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::na_cols_max12 as *mut ::core::ffi::c_int)
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9])
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                );
                CGlobals::desc12[spin as usize][1 as ::core::ffi::c_int as usize] =
                    CGlobals::desc11[spin as usize][1 as ::core::ffi::c_int as usize];
            }
            spin += 1;
        }
    }
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_22598: {
            spin = myworld1;
            if SCF_iter == 1 as ::core::ffi::c_int || all_knum != 1 as ::core::ffi::c_int {
                'port_c_scope_24910: {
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
                    'port_c_scope_22919: {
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
                    'port_c_scope_22922: {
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
                            'port_c_scope_22953: {
                                'port_c_scope_22954: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < size_H1 {
                                        'port_c_scope_22958: {
                                            *H1.offset(i as isize) = *CDM1.offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_22923: {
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
                'port_c_scope_22604: {
                    kloop0 = 0 as ::core::ffi::c_int;
                    while kloop0 < num_kloop0 {
                        'port_c_scope_23082: {
                            kloop = S_knum + kloop0;
                            k1 = *T_KGrids1.offset(kloop as isize);
                            k2 = *T_KGrids2.offset(kloop as isize);
                            k3 = *T_KGrids3.offset(kloop as isize);
                            if SCF_iter == 1 as ::core::ffi::c_int
                                || all_knum != 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_24796: {
                                    'port_c_scope_24797: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::na_rows {
                                            'port_c_scope_24801: {
                                                'port_c_scope_24802: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::na_cols {
                                                        'port_c_scope_24806: {
                                                            *Cs.offset(
                                                                (j * CGlobals::na_rows + i)
                                                                    as isize,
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
                            'port_c_scope_23088: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows {
                                    'port_c_scope_24755: {
                                        'port_c_scope_24756: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_24760: {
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
                            'port_c_scope_23090: {
                                AN = 1 as ::core::ffi::c_int;
                                while AN <= CGlobals::atomnum {
                                    'port_c_scope_24204: {
                                        GA_AN = *order_GA.offset(AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_24209: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_24213: {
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
                                                    'port_c_scope_24225: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_24229: {
                                                                ig = Anum + i;
                                                                brow = (ig
                                                                    - 1 as ::core::ffi::c_int)
                                                                    / CGlobals::nblk;
                                                                prow = brow % CGlobals::np_rows;
                                                                'port_c_scope_24233: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_24237: {
                                                                            jg = Bnum + j;
                                                                            bcol = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk;
                                                                            pcol = bcol
                                                                                % CGlobals::np_cols;
                                                                            if CGlobals::my_prow
                                                                                == prow
                                                                                && CGlobals::my_pcol
                                                                                    == pcol
                                                                            {
                                                                                'port_c_scope_24246: {
                                                                                    il = (brow / CGlobals::np_rows + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    jl = (bcol / CGlobals::np_cols + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    if (CGlobals::my_prow + CGlobals::np_rows) % CGlobals::np_rows >= brow % CGlobals::np_rows {
                                                                                        'port_c_scope_24422: {
                                                                                            if CGlobals::my_prow == prow {
                                                                                                'port_c_scope_24433: {
                                                                                                    il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                }
                                                                                            }
                                                                                            il = il - CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    if (CGlobals::my_pcol + CGlobals::np_cols) % CGlobals::np_cols >= bcol % CGlobals::np_cols {
                                                                                        'port_c_scope_24375: {
                                                                                            if CGlobals::my_pcol == pcol {
                                                                                                'port_c_scope_24386: {
                                                                                                    jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                }
                                                                                            }
                                                                                            jl = jl - CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    if SCF_iter == 1 as ::core::ffi::c_int
                                                                                        || all_knum != 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_24309: {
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
                                'port_c_scope_24034: {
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
                                        'port_c_scope_24053: {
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
                                    } else if CGlobals::scf_eigen_lib_flag
                                        == 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_24056: {
                                            let mut mpiworld: ::core::ffi::c_int = 0;
                                            mpiworld = MPI_Comm_c2f(
                                                *MPI_CommWD2.offset(myworld2 as isize),
                                            );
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
                            if SCF_iter == 1 as ::core::ffi::c_int
                                || all_knum != 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_23739: {
                                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                        'port_c_scope_23948: {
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
                                            'port_c_scope_23950: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_23954: {
                                                        printf(
                                                            b"  Eigenvalues of OLP  %2d  %15.12f\n\0" as *const u8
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
                                    'port_c_scope_23741: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            'port_c_scope_23908: {
                                                if *ko.offset(l as isize) < 0.0f64 {
                                                    *ko.offset(l as isize) = 1.0e-10f64;
                                                }
                                                *koS.offset(l as isize) = *ko.offset(l as isize);
                                            }
                                            l += 1;
                                        }
                                    }
                                    'port_c_scope_23742: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            *ko.offset(l as isize) =
                                                1.0f64 / sqrt(*ko.offset(l as isize));
                                            l += 1;
                                        }
                                    }
                                    'port_c_scope_23743: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::na_rows {
                                            'port_c_scope_23747: {
                                                'port_c_scope_23748: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::na_cols {
                                                        'port_c_scope_23752: {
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
                                                                (j * CGlobals::na_rows + i)
                                                                    as isize,
                                                            ))
                                                            .r = (*Ss.offset(
                                                                (j * CGlobals::na_rows + i)
                                                                    as isize,
                                                            ))
                                                            .r * *ko.offset(jg as isize);
                                                            (*Ss.offset(
                                                                (j * CGlobals::na_rows + i)
                                                                    as isize,
                                                            ))
                                                            .i = (*Ss.offset(
                                                                (j * CGlobals::na_rows + i)
                                                                    as isize,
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
                            'port_c_scope_23096: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                                    'port_c_scope_23701: {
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
                            'port_c_scope_23099: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows * CGlobals::na_cols {
                                    'port_c_scope_23617: {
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
                                'port_c_scope_23414: {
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
                                'port_c_scope_23417: {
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
                            'port_c_scope_23112: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= MaxN {
                                    'port_c_scope_23357: {
                                        *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                                            .offset(l as isize) = *ko.offset(l as isize);
                                    }
                                    l += 1;
                                }
                            }
                            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                                && 0 as ::core::ffi::c_int <= kloop
                            {
                                'port_c_scope_23227: {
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
                                    'port_c_scope_23229: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_23233: {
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
                            'port_c_scope_23115: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows * CGlobals::na_cols {
                                    'port_c_scope_23189: {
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
            'port_c_scope_22608: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_22821: {
                        'port_c_scope_22822: {
                            kloop = 0 as ::core::ffi::c_int;
                            while kloop < T_knum {
                                'port_c_scope_22826: {
                                    ID = *Comm_World_StartID1.offset(spin as isize)
                                        + *(*T_k_ID.offset(spin as isize)).offset(kloop as isize);
                                    MPI_Bcast(
                                        (*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        MaxN + 1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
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
            spin = myworld1;
            kloop = S_knum;
            k1 = *T_KGrids1.offset(kloop as isize);
            k2 = *T_KGrids2.offset(kloop as isize);
            k3 = *T_KGrids3.offset(kloop as isize);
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
            Analytic_Berry_Connection(
                CGlobals::Cluster_HOMO[spin as usize],
                spin,
                kloop,
                n,
                MaxN,
                MP,
                T_k_op,
                k1,
                k2,
                k3,
                S1,
                H1,
                Hs,
                Cs,
                Vs,
                Qs,
                EIGEN,
                ABC,
                VDMs_ABC,
                order_GA,
                all_knum,
                myworld1,
                myworld2,
                MPI_CommWD1,
                MPI_CommWD2,
            );
            dtime(&raw mut EiloopTime);
            if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_22622: {
                    printf(
                        b"\n<Electric_Polarization_BandCol> time1=%lf\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        EiloopTime - SiloopTime,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    dtime(&raw mut SiloopTime);
    if all_knum != 1 as ::core::ffi::c_int {
        'port_c_scope_17627: {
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
                    'port_c_scope_22447: {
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
                    'port_c_scope_22450: {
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
                            'port_c_scope_22481: {
                                'port_c_scope_22482: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < size_H1 {
                                        'port_c_scope_22486: {
                                            *H1.offset(i as isize) = *CDM1.offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_22451: {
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
                'port_c_scope_17631: {
                    kloop0 = 0 as ::core::ffi::c_int;
                    while kloop0 < num_kloop0 {
                        'port_c_scope_17735: {
                            kloop = kloop0 + S_knum;
                            k1 = *T_KGrids1.offset(kloop as isize);
                            k2 = *T_KGrids2.offset(kloop as isize);
                            k3 = *T_KGrids3.offset(kloop as isize);
                            'port_c_scope_17740: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows {
                                    'port_c_scope_22346: {
                                        'port_c_scope_22347: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_22351: {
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
                            'port_c_scope_17742: {
                                AN = 1 as ::core::ffi::c_int;
                                while AN <= CGlobals::atomnum {
                                    'port_c_scope_21770: {
                                        GA_AN = *order_GA.offset(AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_21775: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_21779: {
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
                                                    'port_c_scope_21791: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_21795: {
                                                                ig = Anum + i;
                                                                brow = (ig
                                                                    - 1 as ::core::ffi::c_int)
                                                                    / CGlobals::nblk;
                                                                prow = brow % CGlobals::np_rows;
                                                                'port_c_scope_21799: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_21803: {
                                                                            jg = Bnum + j;
                                                                            bcol = (jg - 1 as ::core::ffi::c_int) / CGlobals::nblk;
                                                                            pcol = bcol
                                                                                % CGlobals::np_cols;
                                                                            if CGlobals::my_prow
                                                                                == prow
                                                                                && CGlobals::my_pcol
                                                                                    == pcol
                                                                            {
                                                                                'port_c_scope_21813: {
                                                                                    il = (brow / CGlobals::np_rows + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    jl = (bcol / CGlobals::np_cols + 1 as ::core::ffi::c_int) * CGlobals::nblk
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    if (CGlobals::my_prow + CGlobals::np_rows) % CGlobals::np_rows >= brow % CGlobals::np_rows {
                                                                                        'port_c_scope_21995: {
                                                                                            if CGlobals::my_prow == prow {
                                                                                                'port_c_scope_22006: {
                                                                                                    il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                }
                                                                                            }
                                                                                            il = il - CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    if (CGlobals::my_pcol + CGlobals::np_cols) % CGlobals::np_cols >= bcol % CGlobals::np_cols {
                                                                                        'port_c_scope_21946: {
                                                                                            if CGlobals::my_pcol == pcol {
                                                                                                'port_c_scope_21957: {
                                                                                                    jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                                }
                                                                                            }
                                                                                            jl = jl - CGlobals::nblk;
                                                                                        }
                                                                                    }
                                                                                    if SCF_iter == 1 as ::core::ffi::c_int
                                                                                        || all_knum != 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_21880: {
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
                                'port_c_scope_21634: {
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
                                'port_c_scope_21637: {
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
                                'port_c_scope_21547: {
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
                                    'port_c_scope_21549: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_21553: {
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
                            'port_c_scope_17753: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= n {
                                    'port_c_scope_21507: {
                                        if *ko.offset(l as isize) < 0.0f64 {
                                            *ko.offset(l as isize) = 1.0e-10f64;
                                        }
                                        *koS.offset(l as isize) = *ko.offset(l as isize);
                                    }
                                    l += 1;
                                }
                            }
                            'port_c_scope_17754: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= n {
                                    *ko.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                                    l += 1;
                                }
                            }
                            'port_c_scope_17755: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows {
                                    'port_c_scope_21344: {
                                        'port_c_scope_21345: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_21349: {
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
                            'port_c_scope_17756: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                                    'port_c_scope_21309: {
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
                            'port_c_scope_17759: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows * CGlobals::na_cols {
                                    'port_c_scope_21225: {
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
                                'port_c_scope_21005: {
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
                                'port_c_scope_21008: {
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
                                'port_c_scope_20909: {
                                    printf(
                                        b"  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        kloop,
                                        *T_KGrids1.offset(kloop as isize),
                                        *T_KGrids2.offset(kloop as isize),
                                        *T_KGrids3.offset(kloop as isize),
                                    );
                                    'port_c_scope_20911: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_20915: {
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
                            'port_c_scope_17772: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::na_rows * CGlobals::na_cols {
                                    'port_c_scope_20878: {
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
                            Analytic_Berry_Connection(
                                CGlobals::Cluster_HOMO[spin as usize],
                                spin,
                                kloop,
                                n,
                                MaxN,
                                MP,
                                T_k_op,
                                k1,
                                k2,
                                k3,
                                S1,
                                H1,
                                Hs,
                                Cs,
                                Vs,
                                Qs,
                                EIGEN,
                                ABC,
                                VDMs_ABC,
                                order_GA,
                                all_knum,
                                myworld1,
                                myworld2,
                                MPI_CommWD1,
                                MPI_CommWD2,
                            );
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
            dtime(&raw mut EiloopTime);
            if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_17637: {
                    printf(
                        b"\n<Electric_Polarization_BandCol> time2=%lf\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        EiloopTime - SiloopTime,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    'port_c_scope_11336: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_17220: {
                tmparray[0 as ::core::ffi::c_int as usize] =
                    (*(*ABC.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)).i;
                tmparray[1 as ::core::ffi::c_int as usize] =
                    (*(*ABC.offset(spin as isize)).offset(1 as ::core::ffi::c_int as isize)).i;
                tmparray[2 as ::core::ffi::c_int as usize] =
                    (*(*ABC.offset(spin as isize)).offset(2 as ::core::ffi::c_int as isize)).i;
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (&raw mut tmparray as *mut ::core::ffi::c_double)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    3 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                'port_c_scope_17225: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_17511: {
                            (*(*ABC.offset(spin as isize)).offset(i as isize)).i =
                                tmparray[i as usize] / sum_weights;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_17226: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_17396: {
                            tmp = ((*(*ABC.offset(spin as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .i * CGlobals::rtv[i as usize]
                                [1 as ::core::ffi::c_int as usize]
                                + (*(*ABC.offset(spin as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .i * CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                                + (*(*ABC.offset(spin as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .i * CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize])
                                / (2.0f64 * PI);
                            loop {
                                'port_c_scope_17421: {
                                    tmp += 1.0f64;
                                }
                                if !(tmp < 0.0f64) {
                                    break;
                                }
                            }
                            j = tmp as ::core::ffi::c_int;
                            be[i as usize] = tmp - j as ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                (*(*ABC.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)).i = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                (*(*ABC.offset(spin as isize)).offset(1 as ::core::ffi::c_int as isize)).i = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                (*(*ABC.offset(spin as isize)).offset(2 as ::core::ffi::c_int as isize)).i = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
            }
            spin += 1;
        }
    }
    Allocate_Free_Electric_Polarization(1 as ::core::ffi::c_int);
    time11 += EP1(
        CntOLP,
        CGlobals::OLPpo,
        CDM,
        &raw mut EPol as *mut [::core::ffi::c_double; 3],
        &raw mut CPol as *mut ::core::ffi::c_double,
        &raw mut EPol_BG as *mut ::core::ffi::c_double,
    );
    Allocate_Free_Electric_Polarization(2 as ::core::ffi::c_int);
    let mut AbsD: ::core::ffi::c_double = 0.;
    let mut E_dpx: ::core::ffi::c_double = 0.;
    let mut E_dpy: ::core::ffi::c_double = 0.;
    let mut E_dpz: ::core::ffi::c_double = 0.;
    let mut C_dpx: ::core::ffi::c_double = 0.;
    let mut C_dpy: ::core::ffi::c_double = 0.;
    let mut C_dpz: ::core::ffi::c_double = 0.;
    let mut E_dpx_BG: ::core::ffi::c_double = 0.;
    let mut E_dpy_BG: ::core::ffi::c_double = 0.;
    let mut E_dpz_BG: ::core::ffi::c_double = 0.;
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_13349: {
            E_dpx = 2.0f64
                * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .i - EPol[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]);
            E_dpy = 2.0f64
                * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize))
                .i - EPol[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]);
            E_dpz = 2.0f64
                * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize))
                .i - EPol[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]);
        }
    } else {
        'port_c_scope_13350: {
            E_dpx = (*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
            .i + (*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
            .i - EPol[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                - EPol[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize];
            E_dpy = (*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize))
            .i + (*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize))
            .i - EPol[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                - EPol[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
            E_dpz = (*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize))
            .i + (*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize))
            .i - EPol[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                - EPol[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
        }
    }
    C_dpx = CPol[0 as ::core::ffi::c_int as usize];
    C_dpy = CPol[1 as ::core::ffi::c_int as usize];
    C_dpz = CPol[2 as ::core::ffi::c_int as usize];
    E_dpx_BG = -EPol_BG[0 as ::core::ffi::c_int as usize];
    E_dpy_BG = -EPol_BG[1 as ::core::ffi::c_int as usize];
    E_dpz_BG = -EPol_BG[2 as ::core::ffi::c_int as usize];
    CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        AU2Debye * (C_dpx + E_dpx + E_dpx_BG);
    CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        AU2Debye * (C_dpy + E_dpy + E_dpy_BG);
    CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        AU2Debye * (C_dpz + E_dpz + E_dpz_BG);
    CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        AU2Debye * C_dpx;
    CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        AU2Debye * C_dpy;
    CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        AU2Debye * C_dpz;
    CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        AU2Debye * E_dpx;
    CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        AU2Debye * E_dpy;
    CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        AU2Debye * E_dpz;
    CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        AU2Debye * E_dpx_BG;
    CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        AU2Debye * E_dpy_BG;
    CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        AU2Debye * E_dpz_BG;
    AbsD = sqrt(
        CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize]
            + CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize]
                * CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                    [2 as ::core::ffi::c_int as usize]
            + CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize]
                * CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                    [3 as ::core::ffi::c_int as usize],
    );
    if myid0 == Host_ID {
        'port_c_scope_11940: {
            if (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_12553: {
                    printf(
                        b"\n*******************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"         Dipole moment (Debye) by the Berry phase        \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"*******************************************************\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" Absolute D %17.8f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                        AbsD,
                    );
                    printf(
                        b"                      Dx                Dy                Dz\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" Total       %17.8f %17.8f %17.8f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" Core        %17.8f %17.8f %17.8f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b" Electron    %17.8f %17.8f %17.8f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    if SpinP_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_12607: {
                            printf(
                                b"   up spin   %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b"   down spin %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                        }
                    } else {
                        'port_c_scope_12608: {
                            printf(
                                b"   up spin   %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b"   down spin %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[1 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                    printf(
                        b" Back ground %17.8f %17.8f %17.8f\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                }
            }
            let mut fp_DPM: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut file_DPM: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
                [u8; 500],
                [::core::ffi::c_char; 500],
            >(
                *b".dpm\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_DPM as *mut ::core::ffi::c_char,
            );
            fp_DPM = fopen(
                &raw mut file_DPM as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_DPM.is_null() {
                'port_c_scope_11947: {
                    fprintf(
                        fp_DPM,
                        b"\n*******************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    fprintf(
                        fp_DPM,
                        b"         Dipole moment (Debye) by the Berry phase        \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    fprintf(
                        fp_DPM,
                        b"*******************************************************\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    fprintf(
                        fp_DPM,
                        b" Absolute D %17.8f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                        AbsD,
                    );
                    fprintf(
                        fp_DPM,
                        b"                      Dx                Dy                Dz\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    fprintf(
                        fp_DPM,
                        b" Total       %17.8f %17.8f %17.8f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[0 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    fprintf(
                        fp_DPM,
                        b" Core        %17.8f %17.8f %17.8f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[1 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    fprintf(
                        fp_DPM,
                        b" Electron    %17.8f %17.8f %17.8f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    if SpinP_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_12027: {
                            fprintf(
                                fp_DPM,
                                b"   up spin   %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                            fprintf(
                                fp_DPM,
                                b"   down spin %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                        }
                    } else {
                        'port_c_scope_12028: {
                            fprintf(
                                fp_DPM,
                                b"   up spin   %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[0 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                            fprintf(
                                fp_DPM,
                                b"   down spin %17.8f %17.8f %17.8f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                AU2Debye
                                    * ((*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .i - EPol[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .i - EPol[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]),
                                AU2Debye
                                    * ((*(*ABC.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .i - EPol[1 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]),
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                    fprintf(
                        fp_DPM,
                        b" Back ground %17.8f %17.8f %17.8f\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize],
                        CGlobals::dipole_moment[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    fclose(fp_DPM);
                }
            } else {
                'port_c_scope_11948: {
                    printf(
                        b"Failure of saving the DPM file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    free(SP_Atoms as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    'port_c_scope_11365: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_11899: {
                free(*ABC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(ABC as *mut ::core::ffi::c_void);
    free(Vs as *mut ::core::ffi::c_void);
    free(Qs as *mut ::core::ffi::c_void);
    'port_c_scope_11369: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_11856: {
                free(*DMs.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(DMs as *mut ::core::ffi::c_void);
    free(VDMs as *mut ::core::ffi::c_void);
    'port_c_scope_11372: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_11819: {
                free(*VDMs_ABC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(VDMs_ABC as *mut ::core::ffi::c_void);
    'port_c_scope_11374: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_11749: {
                Cfree_blacs_system_handle(CGlobals::bhandle11[spin as usize]);
                Cblacs_gridexit(CGlobals::ictxt11[spin as usize]);
                Cfree_blacs_system_handle(CGlobals::bhandle12[spin as usize]);
                Cblacs_gridexit(CGlobals::ictxt12[spin as usize]);
            }
            spin += 1;
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Analytic_Berry_Connection(
    mut Nocc: ::core::ffi::c_int,
    mut spin: ::core::ffi::c_int,
    mut kloop: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut T_k_op: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut S1: *mut ::core::ffi::c_double,
    mut H1: *mut ::core::ffi::c_double,
    mut Hs: *mut dcomplex,
    mut Cs: *mut dcomplex,
    mut Vs: *mut dcomplex,
    mut Qs: *mut dcomplex,
    mut EIGEN: *mut *mut *mut ::core::ffi::c_double,
    mut ABC: *mut *mut dcomplex,
    mut VDMs_ABC: *mut *mut dcomplex,
    mut order_GA: *mut ::core::ffi::c_int,
    mut all_knum: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut myworld2: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut MPI_CommWD2: *mut MPI_Comm,
) {
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut mu: ::core::ffi::c_int = 0;
    let mut nu: ::core::ffi::c_int = 0;
    let mut target_Atom: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut g: ::core::ffi::c_int = 0;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ja: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut il: ::core::ffi::c_int = 0;
    let mut jl: ::core::ffi::c_int = 0;
    let mut bcol: ::core::ffi::c_int = 0;
    let mut pcol: ::core::ffi::c_int = 0;
    let mut brow: ::core::ffi::c_int = 0;
    let mut prow: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut y0: ::core::ffi::c_double = 0.;
    let mut z0: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut omega: ::core::ffi::c_double = 0.;
    let mut asum1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut absA2: ::core::ffi::c_double = 0.;
    let mut absA: ::core::ffi::c_double = 0.;
    let mut xf: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut del: ::core::ffi::c_double = 1.0e-10f64;
    let mut x_cut: ::core::ffi::c_double = 60.0f64;
    let mut ko_ref: ::core::ffi::c_double = 0.;
    let mut v: ::core::ffi::c_double = 0.;
    let mut max_v: ::core::ffi::c_double = 0.;
    let mut absB: ::core::ffi::c_double = 0.;
    let mut rwork: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ei: ::core::ffi::c_double = 0.;
    let mut ej: ::core::ffi::c_double = 0.;
    let mut tol: ::core::ffi::c_double = 1.0e-5f64;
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
    let mut sumA: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sumB: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase: dcomplex = dcomplex { r: 0., i: 0. };
    let mut xdiv: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut mat: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut mat2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut mat3: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut mat4: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A11s: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A12s: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B12s: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C12s: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut sv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    n1 = Nocc;
    n2 = n - Nocc;
    A11s = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n1 as size_t)
            .wrapping_mul(n1 as size_t),
    ) as *mut dcomplex;
    A12s = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n1 as size_t)
            .wrapping_mul(n2 as size_t),
    ) as *mut dcomplex;
    B12s = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n1 as size_t)
            .wrapping_mul(n2 as size_t),
    ) as *mut dcomplex;
    C12s = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n1 as size_t)
            .wrapping_mul(n2 as size_t),
    ) as *mut dcomplex;
    sv = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n1 as size_t),
    ) as *mut ::core::ffi::c_double;
    rwork = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((1 as ::core::ffi::c_int + 4 as ::core::ffi::c_int * n1) as size_t),
    ) as *mut ::core::ffi::c_double;
    lwork = -(1 as ::core::ffi::c_int);
    pzgesvd_(
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n1,
        &raw mut n1,
        A11s,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        sv,
        Qs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        Vs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        &raw mut ctmp,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    lwork = ctmp.r as ::core::ffi::c_int;
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    Cblacs_barrier(
        CGlobals::ictxt2,
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pzgemm_(
        b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n,
        &raw mut n,
        &raw mut n,
        &raw mut alpha,
        *VDMs_ABC.offset(spin as isize),
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        Hs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
        &raw mut beta,
        Cs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
    );
    ia = 1 as ::core::ffi::c_int;
    ja = 1 as ::core::ffi::c_int;
    ib = 1 as ::core::ffi::c_int;
    jb = 1 as ::core::ffi::c_int;
    pzgemr2d_(
        &raw mut n1,
        &raw mut n1,
        Cs,
        &raw mut ia,
        &raw mut ja,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        A11s,
        &raw mut ib,
        &raw mut jb,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        (&raw mut CGlobals::ictxt11 as *mut ::core::ffi::c_int).offset(spin as isize)
            as *mut ::core::ffi::c_int,
    );
    ia = 1 as ::core::ffi::c_int;
    ja = n1 + 1 as ::core::ffi::c_int;
    ib = 1 as ::core::ffi::c_int;
    jb = 1 as ::core::ffi::c_int;
    pzgemr2d_(
        &raw mut n1,
        &raw mut n2,
        Cs,
        &raw mut ia,
        &raw mut ja,
        &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        A12s,
        &raw mut ib,
        &raw mut jb,
        &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        (&raw mut CGlobals::ictxt12 as *mut ::core::ffi::c_int).offset(spin as isize)
            as *mut ::core::ffi::c_int,
    );
    pzgesvd_(
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n1,
        &raw mut n1,
        A11s,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        sv,
        Qs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        Vs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        work,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    'port_c_scope_17909: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::na_cols11[spin as usize] {
            'port_c_scope_20204: {
                jg = CGlobals::np_cols11[spin as usize]
                    * CGlobals::nblk11[spin as usize]
                    * (j / CGlobals::nblk11[spin as usize])
                    + j % CGlobals::nblk11[spin as usize]
                    + (CGlobals::np_cols11[spin as usize] + CGlobals::my_pcol11[spin as usize])
                        % CGlobals::np_cols11[spin as usize]
                        * CGlobals::nblk11[spin as usize];
                'port_c_scope_20206: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows11[spin as usize] {
                        'port_c_scope_20210: {
                            (*Qs.offset((j * CGlobals::na_rows11[spin as usize] + i) as isize))
                                .r /= *sv.offset(jg as isize);
                            (*Qs.offset((j * CGlobals::na_rows11[spin as usize] + i) as isize))
                                .i /= *sv.offset(jg as isize);
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    Cblacs_barrier(
        CGlobals::ictxt11[spin as usize],
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pzgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n1,
        &raw mut n1,
        &raw mut n1,
        &raw mut alpha,
        Vs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        Qs,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        &raw mut beta,
        A11s,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
    );
    Cblacs_barrier(
        CGlobals::ictxt12[spin as usize],
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    pzgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n1,
        &raw mut n2,
        &raw mut n1,
        &raw mut alpha,
        A11s,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        A12s,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
        &raw mut beta,
        B12s,
        &raw mut ONE,
        &raw mut ONE,
        &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9]).offset(spin as isize)
            as *mut ::core::ffi::c_int,
    );
    'port_c_scope_17914: {
        p = 1 as ::core::ffi::c_int;
        while p <= 3 as ::core::ffi::c_int {
            'port_c_scope_17974: {
                'port_c_scope_17975: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows {
                        'port_c_scope_19996: {
                            'port_c_scope_19997: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::na_cols {
                                    'port_c_scope_20001: {
                                        *Qs.offset((j * CGlobals::na_rows + i) as isize) =
                                            Complex(0.0f64, 0.0f64);
                                        *Vs.offset((j * CGlobals::na_rows + i) as isize) =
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
                'port_c_scope_17977: {
                    AN = 1 as ::core::ffi::c_int;
                    while AN <= CGlobals::atomnum {
                        'port_c_scope_19381: {
                            GA_AN = *order_GA.offset(AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_19386: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_19390: {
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
                                        'port_c_scope_19402: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_19406: {
                                                    ig = Anum + i;
                                                    brow = (ig - 1 as ::core::ffi::c_int)
                                                        / CGlobals::nblk;
                                                    prow = brow % CGlobals::np_rows;
                                                    'port_c_scope_19410: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_19414: {
                                                                jg = Bnum + j;
                                                                bcol = (jg
                                                                    - 1 as ::core::ffi::c_int)
                                                                    / CGlobals::nblk;
                                                                pcol = bcol % CGlobals::np_cols;
                                                                if CGlobals::my_prow == prow
                                                                    && CGlobals::my_pcol == pcol
                                                                {
                                                                    'port_c_scope_19424: {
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
                                                                            'port_c_scope_19645: {
                                                                                if CGlobals::my_prow
                                                                                    == prow
                                                                                {
                                                                                    'port_c_scope_19656: {
                                                                                        il = il + (ig - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                    }
                                                                                }
                                                                                il = il - CGlobals::nblk;
                                                                            }
                                                                        }
                                                                        if (CGlobals::my_pcol
                                                                            + CGlobals::np_cols)
                                                                            % CGlobals::np_cols
                                                                            >= bcol
                                                                                % CGlobals::np_cols
                                                                        {
                                                                            'port_c_scope_19593: {
                                                                                if CGlobals::my_pcol
                                                                                    == pcol
                                                                                {
                                                                                    'port_c_scope_19605: {
                                                                                        jl = jl + (jg - 1 as ::core::ffi::c_int) % CGlobals::nblk;
                                                                                    }
                                                                                }
                                                                                jl = jl - CGlobals::nblk;
                                                                            }
                                                                        }
                                                                        (*Qs
                                                                            .offset(
                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            += -*S1.offset(k as isize) * si
                                                                                * *(*CGlobals::atv.offset(Rn as isize)).offset(p as isize);
                                                                        (*Qs
                                                                            .offset(
                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            += *S1.offset(k as isize) * co
                                                                                * *(*CGlobals::atv.offset(Rn as isize)).offset(p as isize);
                                                                        (*Vs
                                                                            .offset(
                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .r
                                                                            += -*H1.offset(k as isize) * si
                                                                                * *(*CGlobals::atv.offset(Rn as isize)).offset(p as isize);
                                                                        (*Vs
                                                                            .offset(
                                                                                ((jl - 1 as ::core::ffi::c_int) * CGlobals::na_rows + il
                                                                                    - 1 as ::core::ffi::c_int) as isize,
                                                                            ))
                                                                            .i
                                                                            += *H1.offset(k as isize) * co
                                                                                * *(*CGlobals::atv.offset(Rn as isize)).offset(p as isize);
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
                'port_c_scope_17978: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_19348: {
                            (*Cs.offset(i as isize)).r = 0.0f64;
                            (*Cs.offset(i as isize)).i = 0.0f64;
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
                    b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut alpha,
                    Qs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                    Hs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                    &raw mut beta,
                    Cs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                );
                'port_c_scope_17981: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_19264: {
                            (*Qs.offset(i as isize)).r = 0.0f64;
                            (*Qs.offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
                Cblacs_barrier(
                    CGlobals::ictxt2,
                    b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                );
                'port_c_scope_17983: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_19225: {
                            (*Hs.offset(i as isize)).i = -(*Hs.offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                pzgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut alpha,
                    Hs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                    Cs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                    &raw mut beta,
                    Qs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                );
                'port_c_scope_17985: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_19151: {
                            (*Hs.offset(i as isize)).i = -(*Hs.offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_17986: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_19118: {
                            (*Cs.offset(i as isize)).r = 0.0f64;
                            (*Cs.offset(i as isize)).i = 0.0f64;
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
                    b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut alpha,
                    Vs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                    Hs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                    &raw mut beta,
                    Cs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                );
                'port_c_scope_17989: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_19034: {
                            (*Vs.offset(i as isize)).r = 0.0f64;
                            (*Vs.offset(i as isize)).i = 0.0f64;
                        }
                        i += 1;
                    }
                }
                Cblacs_barrier(
                    CGlobals::ictxt2,
                    b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                );
                'port_c_scope_17991: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_18994: {
                            (*Hs.offset(i as isize)).i = -(*Hs.offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                pzgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut alpha,
                    Hs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                    Cs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                    &raw mut beta,
                    Vs,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                );
                'port_c_scope_17993: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows * CGlobals::na_cols {
                        'port_c_scope_18916: {
                            (*Hs.offset(i as isize)).i = -(*Hs.offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                ia = 1 as ::core::ffi::c_int;
                ja = n1 + 1 as ::core::ffi::c_int;
                ib = 1 as ::core::ffi::c_int;
                jb = 1 as ::core::ffi::c_int;
                pzgemr2d_(
                    &raw mut n1,
                    &raw mut n2,
                    Qs,
                    &raw mut ia,
                    &raw mut ja,
                    &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                    A12s,
                    &raw mut ib,
                    &raw mut jb,
                    &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9])
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::ictxt12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                );
                ia = 1 as ::core::ffi::c_int;
                ja = n1 + 1 as ::core::ffi::c_int;
                ib = 1 as ::core::ffi::c_int;
                jb = 1 as ::core::ffi::c_int;
                pzgemr2d_(
                    &raw mut n1,
                    &raw mut n2,
                    Vs,
                    &raw mut ia,
                    &raw mut ja,
                    &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                    C12s,
                    &raw mut ib,
                    &raw mut jb,
                    &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9])
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    (&raw mut CGlobals::ictxt12 as *mut ::core::ffi::c_int).offset(spin as isize)
                        as *mut ::core::ffi::c_int,
                );
                'port_c_scope_18004: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows12[spin as usize] {
                        'port_c_scope_18432: {
                            ig = CGlobals::np_rows12[spin as usize]
                                * CGlobals::nblk12[spin as usize]
                                * (i / CGlobals::nblk12[spin as usize])
                                + i % CGlobals::nblk12[spin as usize]
                                + (CGlobals::np_rows12[spin as usize]
                                    + CGlobals::my_prow12[spin as usize])
                                    % CGlobals::np_rows12[spin as usize]
                                    * CGlobals::nblk12[spin as usize]
                                + 1 as ::core::ffi::c_int;
                            ei = *(*(*EIGEN.offset(spin as isize)).offset(kloop as isize))
                                .offset(ig as isize);
                            'port_c_scope_18435: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::na_cols12[spin as usize] {
                                    'port_c_scope_18439: {
                                        jg = CGlobals::np_cols12[spin as usize]
                                            * CGlobals::nblk12[spin as usize]
                                            * (j / CGlobals::nblk12[spin as usize])
                                            + j % CGlobals::nblk12[spin as usize]
                                            + (CGlobals::np_cols12[spin as usize]
                                                + CGlobals::my_pcol12[spin as usize])
                                                % CGlobals::np_cols12[spin as usize]
                                                * CGlobals::nblk12[spin as usize]
                                            + n1
                                            + 1 as ::core::ffi::c_int;
                                        ej = *(*(*EIGEN.offset(spin as isize))
                                            .offset(kloop as isize))
                                        .offset(jg as isize);
                                        d = ei - ej;
                                        tmp1 = d / (d * d + del);
                                        (*C12s.offset(
                                            (j * CGlobals::na_rows12[spin as usize] + i) as isize,
                                        ))
                                        .r = ((*C12s.offset(
                                            (j * CGlobals::na_rows12[spin as usize] + i) as isize,
                                        ))
                                        .r - ei
                                            * (*A12s.offset(
                                                (j * CGlobals::na_rows12[spin as usize] + i)
                                                    as isize,
                                            ))
                                            .r)
                                            * tmp1;
                                        (*C12s.offset(
                                            (j * CGlobals::na_rows12[spin as usize] + i) as isize,
                                        ))
                                        .i = ((*C12s.offset(
                                            (j * CGlobals::na_rows12[spin as usize] + i) as isize,
                                        ))
                                        .i - ei
                                            * (*A12s.offset(
                                                (j * CGlobals::na_rows12[spin as usize] + i)
                                                    as isize,
                                            ))
                                            .i)
                                            * tmp1;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Cblacs_barrier(
                    CGlobals::ictxt12[spin as usize],
                    b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                );
                pzgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n1,
                    &raw mut n1,
                    &raw mut n2,
                    &raw mut alpha,
                    B12s,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9])
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    C12s,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut *(&raw mut CGlobals::desc12 as *mut [::core::ffi::c_int; 9])
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                    &raw mut beta,
                    A11s,
                    &raw mut ONE,
                    &raw mut ONE,
                    &raw mut *(&raw mut CGlobals::desc11 as *mut [::core::ffi::c_int; 9])
                        .offset(spin as isize) as *mut ::core::ffi::c_int,
                );
                asum1[0 as ::core::ffi::c_int as usize] = 0.0f64;
                asum1[1 as ::core::ffi::c_int as usize] = 0.0f64;
                'port_c_scope_18009: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::na_rows11[spin as usize] {
                        'port_c_scope_18069: {
                            ig = CGlobals::np_rows11[spin as usize]
                                * CGlobals::nblk11[spin as usize]
                                * (i / CGlobals::nblk11[spin as usize])
                                + i % CGlobals::nblk11[spin as usize]
                                + (CGlobals::np_rows11[spin as usize]
                                    + CGlobals::my_prow11[spin as usize])
                                    % CGlobals::np_rows11[spin as usize]
                                    * CGlobals::nblk11[spin as usize];
                            'port_c_scope_18071: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::na_cols11[spin as usize] {
                                    'port_c_scope_18075: {
                                        jg = CGlobals::np_cols11[spin as usize]
                                            * CGlobals::nblk11[spin as usize]
                                            * (j / CGlobals::nblk11[spin as usize])
                                            + j % CGlobals::nblk11[spin as usize]
                                            + (CGlobals::np_cols11[spin as usize]
                                                + CGlobals::my_pcol11[spin as usize])
                                                % CGlobals::np_cols11[spin as usize]
                                                * CGlobals::nblk11[spin as usize];
                                        if ig == jg {
                                            'port_c_scope_18079: {
                                                asum1[0 as ::core::ffi::c_int as usize] += (*A11s
                                                    .offset(
                                                        (j * CGlobals::na_rows11[spin as usize] + i)
                                                            as isize,
                                                    ))
                                                .r;
                                                asum1[1 as ::core::ffi::c_int as usize] += (*A11s
                                                    .offset(
                                                        (j * CGlobals::na_rows11[spin as usize] + i)
                                                            as isize,
                                                    ))
                                                .i;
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
                (*(*ABC.offset(spin as isize)).offset((p - 1 as ::core::ffi::c_int) as isize)).r -=
                    *T_k_op.offset(kloop as isize) as ::core::ffi::c_double
                        * asum1[0 as ::core::ffi::c_int as usize];
                (*(*ABC.offset(spin as isize)).offset((p - 1 as ::core::ffi::c_int) as isize)).i -=
                    *T_k_op.offset(kloop as isize) as ::core::ffi::c_double
                        * asum1[1 as ::core::ffi::c_int as usize];
            }
            p += 1;
        }
    }
    free(A11s as *mut ::core::ffi::c_void);
    free(A12s as *mut ::core::ffi::c_void);
    free(B12s as *mut ::core::ffi::c_void);
    free(C12s as *mut ::core::ffi::c_void);
    free(sv as *mut ::core::ffi::c_void);
    free(rwork as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn EP1(
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EPol: *mut [::core::ffi::c_double; 3],
    mut CPol: *mut ::core::ffi::c_double,
    mut EPol_BG: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut My_EPol: [[::core::ffi::c_double; 3]; 2] = [[0.; 3]; 2];
    let mut matx: ::core::ffi::c_double = 0.;
    let mut maty: ::core::ffi::c_double = 0.;
    let mut matz: ::core::ffi::c_double = 0.;
    let mut Rx: ::core::ffi::c_double = 0.;
    let mut Ry: ::core::ffi::c_double = 0.;
    let mut Rz: ::core::ffi::c_double = 0.;
    let mut My_CPol: [::core::ffi::c_double; 3] = [0.; 3];
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut charge: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut My_E_dpx_BG: ::core::ffi::c_double = 0.;
    let mut My_E_dpy_BG: ::core::ffi::c_double = 0.;
    let mut My_E_dpz_BG: ::core::ffi::c_double = 0.;
    let mut cden_BG: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Calc_OLPpo(OLPpo);
    'port_c_scope_14251: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_15528: {
                My_EPol[spin as usize][0 as ::core::ffi::c_int as usize] = 0.0f64;
                My_EPol[spin as usize][1 as ::core::ffi::c_int as usize] = 0.0f64;
                My_EPol[spin as usize][2 as ::core::ffi::c_int as usize] = 0.0f64;
            }
            spin += 1;
        }
    }
    'port_c_scope_14252: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14928: {
                'port_c_scope_14929: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_14933: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                            'port_c_scope_14937: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_14941: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Rn = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                        l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                        l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                        l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                            .offset(3 as ::core::ffi::c_int as isize);
                                        Rx = l1 as ::core::ffi::c_double
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                            + l2 as ::core::ffi::c_double
                                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                                    [1 as ::core::ffi::c_int as usize]
                                            + l3 as ::core::ffi::c_double
                                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                                    [1 as ::core::ffi::c_int as usize];
                                        Ry = l1 as ::core::ffi::c_double
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                            + l2 as ::core::ffi::c_double
                                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                                    [2 as ::core::ffi::c_int as usize]
                                            + l3 as ::core::ffi::c_double
                                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                                    [2 as ::core::ffi::c_int as usize];
                                        Rz = l1 as ::core::ffi::c_double
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                            + l2 as ::core::ffi::c_double
                                                * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                                    [3 as ::core::ffi::c_int as usize]
                                            + l3 as ::core::ffi::c_double
                                                * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                                    [3 as ::core::ffi::c_int as usize];
                                        'port_c_scope_14952: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_14956: {
                                                    'port_c_scope_14957: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_14961: {
                                                                matx =
                                                                    *(*(*(*(*(*OLPpo.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        - (Rx - *(*CGlobals::Gxyz
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )) * *(*(*(*OLP0
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                maty =
                                                                    *(*(*(*(*(*OLPpo.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        - (Ry - *(*CGlobals::Gxyz
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )) * *(*(*(*OLP0
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                matz =
                                                                    *(*(*(*(*(*OLPpo.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        - (Rz - *(*CGlobals::Gxyz
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )) * *(*(*(*OLP0
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                My_EPol[spin as usize][0
                                                                    as ::core::ffi::c_int
                                                                    as usize] += *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * matx;
                                                                My_EPol[spin as usize][1
                                                                    as ::core::ffi::c_int
                                                                    as usize] += *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * maty;
                                                                My_EPol[spin as usize][2
                                                                    as ::core::ffi::c_int
                                                                    as usize] += *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * matz;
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
            }
            spin += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_14254: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14868: {
                MPI_Allreduce(
                    (&raw mut *(&raw mut My_EPol as *mut [::core::ffi::c_double; 3])
                        .offset(spin as isize) as *mut ::core::ffi::c_double)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    (&raw mut *EPol.offset(spin as isize) as *mut ::core::ffi::c_double)
                        .offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    3 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    My_CPol[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_CPol[1 as ::core::ffi::c_int as usize] = 0.0f64;
    My_CPol[2 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_14258: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_14738: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                x = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                y = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                z = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                charge = *CGlobals::Spe_Core_Charge.offset(Cwan as isize);
                My_CPol[0 as ::core::ffi::c_int as usize] += charge * x;
                My_CPol[1 as ::core::ffi::c_int as usize] += charge * y;
                My_CPol[2 as ::core::ffi::c_int as usize] += charge * z;
            }
            Mc_AN += 1;
        }
    }
    MPI_Allreduce(
        (&raw mut My_CPol as *mut ::core::ffi::c_double).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
        CPol.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3;
    My_E_dpx_BG = 0.0f64;
    My_E_dpy_BG = 0.0f64;
    My_E_dpz_BG = 0.0f64;
    'port_c_scope_14265: {
        BN = 0 as ::core::ffi::c_int;
        while BN < CGlobals::My_NumGridB_AB {
            'port_c_scope_14430: {
                GN = BN + GNs;
                n1 = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid3);
                n2 = (GN - n1 * CGlobals::Ngrid2 * CGlobals::Ngrid3) / CGlobals::Ngrid3;
                n3 = GN - n1 * CGlobals::Ngrid2 * CGlobals::Ngrid3 - n2 * CGlobals::Ngrid3;
                x = n1 as ::core::ffi::c_double
                    * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + n2 as ::core::ffi::c_double
                        * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + n3 as ::core::ffi::c_double
                        * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + CGlobals::Grid_Origin[1 as ::core::ffi::c_int as usize];
                y = n1 as ::core::ffi::c_double
                    * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + n2 as ::core::ffi::c_double
                        * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + n3 as ::core::ffi::c_double
                        * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + CGlobals::Grid_Origin[2 as ::core::ffi::c_int as usize];
                z = n1 as ::core::ffi::c_double
                    * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + n2 as ::core::ffi::c_double
                        * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + n3 as ::core::ffi::c_double
                        * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + CGlobals::Grid_Origin[3 as ::core::ffi::c_int as usize];
                My_E_dpx_BG += x;
                My_E_dpy_BG += y;
                My_E_dpz_BG += z;
            }
            BN += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_E_dpx_BG as *const ::core::ffi::c_void,
        EPol_BG.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        &raw mut My_E_dpy_BG as *const ::core::ffi::c_void,
        EPol_BG.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        &raw mut My_E_dpz_BG as *const ::core::ffi::c_void,
        EPol_BG.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    cden_BG = CGlobals::system_charge / CGlobals::Cell_Volume;
    *EPol_BG.offset(0 as ::core::ffi::c_int as isize) =
        *EPol_BG.offset(0 as ::core::ffi::c_int as isize) * CGlobals::GridVol * cden_BG;
    *EPol_BG.offset(1 as ::core::ffi::c_int as isize) =
        *EPol_BG.offset(1 as ::core::ffi::c_int as isize) * CGlobals::GridVol * cden_BG;
    *EPol_BG.offset(2 as ::core::ffi::c_int as isize) =
        *EPol_BG.offset(2 as ::core::ffi::c_int as isize) * CGlobals::GridVol * cden_BG;
    return 0.0f64;
}
#[no_mangle]
pub unsafe extern "C" fn Calc_OLPpo(
    mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Rnk: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut L1: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut M1: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut tmpx: ::core::ffi::c_double = 0.;
    let mut tmpy: ::core::ffi::c_double = 0.;
    let mut tmpz: ::core::ffi::c_double = 0.;
    let mut bc: ::core::ffi::c_double = 0.;
    let mut dv: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut ChiVx: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_ChiVx: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVy: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVz: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_Orbs_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_OLPpox: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLPpoy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLPpoz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut TStime0: ::core::ffi::c_double = 0.;
    let mut TEtime0: ::core::ffi::c_double = 0.;
    let mut TStime1: ::core::ffi::c_double = 0.;
    let mut TEtime1: ::core::ffi::c_double = 0.;
    let mut TStime2: ::core::ffi::c_double = 0.;
    let mut TEtime2: ::core::ffi::c_double = 0.;
    let mut TStime3: ::core::ffi::c_double = 0.;
    let mut TEtime3: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    ChiVx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15611: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17093: {
                let fresh8 = &raw mut *ChiVx.offset(i as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVy = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15613: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17045: {
                let fresh9 = &raw mut *ChiVy.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15615: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_16997: {
                let fresh10 = &raw mut *ChiVz.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_ChiVx = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVy = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVz = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_Orbs_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_OLPpox = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15621: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_16893: {
                let fresh11 = &raw mut *tmp_OLPpox.offset(i as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLPpoy = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15623: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_16845: {
                let fresh12 = &raw mut *tmp_OLPpoy.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLPpoz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15625: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_16797: {
                let fresh13 = &raw mut *tmp_OLPpoz.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_15626: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_15873: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                'port_c_scope_15878: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NO0 {
                        'port_c_scope_16512: {
                            'port_c_scope_16513: {
                                Nc = 0 as ::core::ffi::c_int;
                                while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                                    'port_c_scope_16517: {
                                        GNc = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        GRc = *(*CGlobals::CellListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        Get_Grid_XYZ(
                                            GNc,
                                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                                        );
                                        x = Cxyz[1 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(GRc as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                        y = Cxyz[2 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(GRc as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                        z = Cxyz[3 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(GRc as isize))
                                                .offset(3 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                        *(*ChiVx.offset(i as isize)).offset(Nc as isize) = x
                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                .offset(Nc as isize))
                                            .offset(i as isize)
                                                as ::core::ffi::c_double;
                                        *(*ChiVy.offset(i as isize)).offset(Nc as isize) = y
                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                .offset(Nc as isize))
                                            .offset(i as isize)
                                                as ::core::ffi::c_double;
                                        *(*ChiVz.offset(i as isize)).offset(Nc as isize) = z
                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                .offset(Nc as isize))
                                            .offset(i as isize)
                                                as ::core::ffi::c_double;
                                    }
                                    Nc += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_15879: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_15905: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                            Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            NO1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                            'port_c_scope_15911: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_16388: {
                                        'port_c_scope_16389: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NO1 {
                                                'port_c_scope_16393: {
                                                    *(*tmp_OLPpox.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                    *(*tmp_OLPpoy.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                    *(*tmp_OLPpoz.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_15912: {
                                Nog = 0 as ::core::ffi::c_int;
                                while Nog
                                    < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                        .offset(h_AN as isize)
                                {
                                    'port_c_scope_16061: {
                                        Nc = *(*(*CGlobals::GListTAtoms1.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        Nh = *(*(*CGlobals::GListTAtoms2.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        'port_c_scope_16064: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_16276: {
                                                    *tmp_ChiVx.offset(i as isize) = *(*ChiVx
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                    *tmp_ChiVy.offset(i as isize) = *(*ChiVy
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                    *tmp_ChiVz.offset(i as isize) = *(*ChiVz
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        if *CGlobals::G2ID.offset(Gh_AN as isize) == myid {
                                            'port_c_scope_16183: {
                                                'port_c_scope_16225: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NO1 {
                                                        'port_c_scope_16229: {
                                                            *tmp_Orbs_Grid.offset(j as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mh_AN as isize))
                                                                .offset(Nh as isize))
                                                                .offset(j as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_16184: {
                                                'port_c_scope_16185: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NO1 {
                                                        'port_c_scope_16189: {
                                                            *tmp_Orbs_Grid.offset(j as isize) =
                                                                *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(Nog as isize))
                                                                .offset(j as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        }
                                        'port_c_scope_16066: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_16070: {
                                                    tmpx = *tmp_ChiVx.offset(i as isize);
                                                    tmpy = *tmp_ChiVy.offset(i as isize);
                                                    tmpz = *tmp_ChiVz.offset(i as isize);
                                                    'port_c_scope_16074: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < NO1 {
                                                            'port_c_scope_16078: {
                                                                *(*tmp_OLPpox
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpx
                                                                    * *tmp_Orbs_Grid
                                                                        .offset(j as isize);
                                                                *(*tmp_OLPpoy
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpy
                                                                    * *tmp_Orbs_Grid
                                                                        .offset(j as isize);
                                                                *(*tmp_OLPpoz
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpz
                                                                    * *tmp_Orbs_Grid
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
                                    Nog += 1;
                                }
                            }
                            'port_c_scope_15913: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_15917: {
                                        'port_c_scope_15918: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NO1 {
                                                'port_c_scope_15922: {
                                                    *(*(*(*(*(*OLPpo.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = *(*tmp_OLPpox
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
                                                    *(*(*(*(*(*OLPpo.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = *(*tmp_OLPpoy
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
                                                    *(*(*(*(*(*OLPpo.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = *(*tmp_OLPpoz
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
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
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_15627: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_15847: {
                free(*ChiVx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVx as *mut ::core::ffi::c_void);
    'port_c_scope_15629: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_15814: {
                free(*ChiVy.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVy as *mut ::core::ffi::c_void);
    'port_c_scope_15631: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_15781: {
                free(*ChiVz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVz as *mut ::core::ffi::c_void);
    free(tmp_ChiVx as *mut ::core::ffi::c_void);
    free(tmp_ChiVy as *mut ::core::ffi::c_void);
    free(tmp_ChiVz as *mut ::core::ffi::c_void);
    free(tmp_Orbs_Grid as *mut ::core::ffi::c_void);
    'port_c_scope_15637: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_15720: {
                free(*tmp_OLPpox.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpox as *mut ::core::ffi::c_void);
    'port_c_scope_15639: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_15687: {
                free(*tmp_OLPpoy.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpoy as *mut ::core::ffi::c_void);
    'port_c_scope_15641: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_15653: {
                free(*tmp_OLPpoz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpoz as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_Electric_Polarization(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut size_OLPpo: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut direction: ::core::ffi::c_int = 0;
    let mut order: ::core::ffi::c_int = 0;
    let mut order_max: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    order_max = 1 as ::core::ffi::c_int;
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_13849: {
            CGlobals::OLPpo = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
                    as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_13851: {
                direction = 0 as ::core::ffi::c_int;
                while direction < 3 as ::core::ffi::c_int {
                    'port_c_scope_13895: {
                        let fresh3 = &raw mut *CGlobals::OLPpo.offset(direction as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(order_max as size_t),
                        )
                            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13897: {
                            order = 0 as ::core::ffi::c_int;
                            while order < order_max {
                                'port_c_scope_13901: {
                                    let fresh4 = &raw mut *(*CGlobals::OLPpo
                                        .offset(direction as isize))
                                    .offset(order as isize);
                                    *fresh4 =
                                        malloc(
                                            (::core::mem::size_of::<
                                                *mut *mut *mut ::core::ffi::c_double,
                                            >()
                                                as size_t)
                                                .wrapping_mul(
                                                    (CGlobals::Matomnum + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut *mut *mut ::core::ffi::c_double;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    'port_c_scope_13904: {
                                        Mc_AN = 0 as ::core::ffi::c_int;
                                        while Mc_AN <= CGlobals::Matomnum {
                                            'port_c_scope_13908: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_14083: {
                                                        Gc_AN = 0 as ::core::ffi::c_int;
                                                        tno0 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_14084: {
                                                        Gc_AN =
                                                            *CGlobals::M2G.offset(Mc_AN as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno0 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                    }
                                                }
                                                let fresh5 = &raw mut *(*(*CGlobals::OLPpo
                                                    .offset(direction as isize))
                                                .offset(order as isize))
                                                .offset(Mc_AN as isize);
                                                *fresh5 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_13911: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_13915: {
                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_14000: {
                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_14001: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                }
                                                            }
                                                            let fresh6 =
                                                                &raw mut *(*(*(*CGlobals::OLPpo
                                                                    .offset(direction as isize))
                                                                .offset(order as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize);
                                                            *fresh6 = malloc(
                                                                (::core::mem::size_of::<
                                                                    *mut ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(tno0 as size_t),
                                                            )
                                                                as *mut *mut ::core::ffi::c_double;
                                                            'port_c_scope_13918: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_13930: {
                                                                        let fresh7 = &raw mut *(*(*(*(*CGlobals::OLPpo
                                                                            .offset(direction as isize))
                                                                            .offset(order as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize);
                                                                        *fresh7 = malloc(
                                                                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                .wrapping_mul(tno1 as size_t),
                                                                        ) as *mut ::core::ffi::c_double;
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            size_OLPpo += tno0 * tno1;
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                            Mc_AN += 1;
                                        }
                                    }
                                }
                                order += 1;
                            }
                        }
                    }
                    direction += 1;
                }
            }
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_13860: {
                    PrintMemory(
                        b"Allocate_Free_Electric_Polarization: OLPpo\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(size_OLPpo as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_13562: {
            'port_c_scope_13563: {
                direction = 0 as ::core::ffi::c_int;
                while direction < 3 as ::core::ffi::c_int {
                    'port_c_scope_13582: {
                        'port_c_scope_13583: {
                            order = 0 as ::core::ffi::c_int;
                            while order < order_max {
                                'port_c_scope_13599: {
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    'port_c_scope_13601: {
                                        Mc_AN = 0 as ::core::ffi::c_int;
                                        while Mc_AN <= CGlobals::Matomnum {
                                            'port_c_scope_13621: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_13773: {
                                                        Gc_AN = 0 as ::core::ffi::c_int;
                                                        tno0 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_13774: {
                                                        Gc_AN =
                                                            *CGlobals::M2G.offset(Mc_AN as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno0 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                    }
                                                }
                                                'port_c_scope_13623: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_13647: {
                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_13716: {
                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_13717: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                }
                                                            }
                                                            'port_c_scope_13649: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_13677: {
                                                                        free(
                                                                            *(*(*(*(*CGlobals::OLPpo.offset(direction as isize))
                                                                                .offset(order as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                        );
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            free(
                                                                *(*(*(*CGlobals::OLPpo
                                                                    .offset(direction as isize))
                                                                .offset(order as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::OLPpo
                                                        .offset(direction as isize))
                                                    .offset(order as isize))
                                                    .offset(Mc_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            Mc_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::OLPpo.offset(direction as isize))
                                            .offset(order as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                order += 1;
                            }
                        }
                        free(
                            *CGlobals::OLPpo.offset(direction as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    direction += 1;
                }
            }
            free(CGlobals::OLPpo as *mut ::core::ffi::c_void);
            CGlobals::OLPpo =
                ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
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
        pub(super) static mut Rp: *mut dcomplex;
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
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
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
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
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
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
        pub(super) static mut W: ::core::ffi::c_double;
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
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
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
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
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
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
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
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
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
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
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
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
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
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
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
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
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
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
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
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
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
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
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
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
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
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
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
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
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
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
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
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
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
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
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
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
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
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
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
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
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
        pub(super) static mut na_rows: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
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
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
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
        pub(super) static mut nblk2: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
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
    #[no_mangle]
    pub static mut nblk11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_rows11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut np_cols11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_cols11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut np_rows11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_cols_max11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_rows_max11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut my_pcol11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut my_prow11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut bhandle11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut ictxt11: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut desc11: [[::core::ffi::c_int; 9]; 2] = [[0; 9]; 2];
    #[no_mangle]
    pub static mut np_rows12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut np_cols12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_rows12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_cols12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut nblk12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_rows_max12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut na_cols_max12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut my_pcol12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut my_prow12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut ictxt12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut bhandle12: [::core::ffi::c_int; 2] = [0; 2];
    #[no_mangle]
    pub static mut desc12: [[::core::ffi::c_int; 9]; 2] = [[0; 9]; 2];
    #[no_mangle]
    pub static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
