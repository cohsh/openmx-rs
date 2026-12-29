// Original source: source/Band_DFT_NonCol_GB.c.
// /**********************************************************************
//
//   Band_DFT_NonCol_GB.c:
//
//      Band_DFT_NonCol_GB.c is a subroutine to perform band calculations based on a non-collinear DFT by including generalized Bloch theorem. This subroutine is a modified version of Band_DFT_NonCol.c released previously by Prof. T. Ozaki
//
//   Log of Band_DFT_NonCol_GB.c:
//
//     Modified by T. B. Prayitno (supervised by Prof. F. Ishii)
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn EigenBand_lapack(
        A: *mut *mut dcomplex,
        W: *mut ::core::ffi::c_double,
        N0: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        ev_flag: ::core::ffi::c_int,
    );
    fn Eigen_PHH(
        MPI_Current_Comm_WD: MPI_Comm,
        ac: *mut *mut dcomplex,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
        bcast_flag: ::core::ffi::c_int,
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
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn Make_Comm_Worlds(
        MPI_Current_Comm_WD: MPI_Comm,
        myid0: ::core::ffi::c_int,
        numprocs0: ::core::ffi::c_int,
        Num_Comm_World: ::core::ffi::c_int,
        myworld1: *mut ::core::ffi::c_int,
        MPI_CommWD: *mut MPI_Comm,
        NPROCS1_ID: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS1_WD: *mut ::core::ffi::c_int,
        Comm_World_StartID: *mut ::core::ffi::c_int,
    );
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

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
    fn MPI_Comm_create(
        comm: MPI_Comm,
        group: MPI_Group,
        newcomm: *mut MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_group(comm: MPI_Comm, group: *mut MPI_Group) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Group_free(group: *mut MPI_Group) -> ::core::ffi::c_int;
    fn MPI_Group_incl(
        group: MPI_Group,
        n: ::core::ffi::c_int,
        ranks: *const ::core::ffi::c_int,
        newgroup: *mut MPI_Group,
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
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_get_num_procs() -> ::core::ffi::c_int;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Group = *mut ompi_group_t;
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Shift_K_Point: ::core::ffi::c_double = 1.0e-12f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
pub const MPI_PROD: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_prod).cast();
#[no_mangle]
pub unsafe extern "C" fn Band_DFT_NonCol_GB(
    mut SCF_iter: ::core::ffi::c_int,
    mut koSU: *mut ::core::ffi::c_double,
    mut koSL: *mut ::core::ffi::c_double,
    mut SU: *mut *mut dcomplex,
    mut SL: *mut *mut dcomplex,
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
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut ii1: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mn: ::core::ffi::c_int = 0;
    let mut lmn: ::core::ffi::c_int = 0;
    let mut lmax: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut ja: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut RnB: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut loop_num: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut sum_weights: ::core::ffi::c_double = 0.;
    let mut Imdum2: ::core::ffi::c_double = 0.;
    let mut Imsum: ::core::ffi::c_double = 0.;
    let mut ImsumE: ::core::ffi::c_double = 0.;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut snum_i: ::core::ffi::c_double = 0.;
    let mut snum_j: ::core::ffi::c_double = 0.;
    let mut snum_k: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut sum_r0: ::core::ffi::c_double = 0.;
    let mut sum_i0: ::core::ffi::c_double = 0.;
    let mut sum_r1: ::core::ffi::c_double = 0.;
    let mut sum_i1: ::core::ffi::c_double = 0.;
    let mut sum_r00: ::core::ffi::c_double = 0.;
    let mut sum_i00: ::core::ffi::c_double = 0.;
    let mut sum_r01: ::core::ffi::c_double = 0.;
    let mut sum_i01: ::core::ffi::c_double = 0.;
    let mut sum_r10: ::core::ffi::c_double = 0.;
    let mut sum_i10: ::core::ffi::c_double = 0.;
    let mut sum_r11: ::core::ffi::c_double = 0.;
    let mut sum_i11: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut AcP: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut EIGEN: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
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
    let mut d11: ::core::ffi::c_double = 0.;
    let mut d12: ::core::ffi::c_double = 0.;
    let mut d13: ::core::ffi::c_double = 0.;
    let mut d14: ::core::ffi::c_double = 0.;
    let mut d15: ::core::ffi::c_double = 0.;
    let mut d16: ::core::ffi::c_double = 0.;
    let mut VecFkw: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut VecFkwE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut k_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut T_k_op: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_k_ID: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut e1: ::core::ffi::c_int = 0;
    let mut s1: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut num_kloop0: ::core::ffi::c_int = 0;
    let mut KGrids1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut KGrids2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut KGrids3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut T_KGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut u2: ::core::ffi::c_double = 0.;
    let mut v2: ::core::ffi::c_double = 0.;
    let mut uv: ::core::ffi::c_double = 0.;
    let mut vu: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut kw: ::core::ffi::c_double = 0.;
    let mut eig: ::core::ffi::c_double = 0.;
    let mut Fkw: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut qRn: ::core::ffi::c_double = 0.;
    let mut si1: ::core::ffi::c_double = 0.;
    let mut co1: ::core::ffi::c_double = 0.;
    let mut si2: ::core::ffi::c_double = 0.;
    let mut co2: ::core::ffi::c_double = 0.;
    let mut Resum: ::core::ffi::c_double = 0.;
    let mut ResumE: ::core::ffi::c_double = 0.;
    let mut Redum: ::core::ffi::c_double = 0.;
    let mut Redum2: ::core::ffi::c_double = 0.;
    let mut Imdum: ::core::ffi::c_double = 0.;
    let mut ResumA: ::core::ffi::c_double = 0.;
    let mut ResumEA: ::core::ffi::c_double = 0.;
    let mut RedumA: ::core::ffi::c_double = 0.;
    let mut Redum2A: ::core::ffi::c_double = 0.;
    let mut ImdumA: ::core::ffi::c_double = 0.;
    let mut ResumB: ::core::ffi::c_double = 0.;
    let mut RedumB: ::core::ffi::c_double = 0.;
    let mut Redum2B: ::core::ffi::c_double = 0.;
    let mut ImdumB: ::core::ffi::c_double = 0.;
    let mut ResumC: ::core::ffi::c_double = 0.;
    let mut RedumC: ::core::ffi::c_double = 0.;
    let mut Redum2C: ::core::ffi::c_double = 0.;
    let mut ImdumC: ::core::ffi::c_double = 0.;
    let mut RedumD: ::core::ffi::c_double = 0.;
    let mut ImdumD: ::core::ffi::c_double = 0.;
    let mut Imdum2D: ::core::ffi::c_double = 0.;
    let mut ImsumED: ::core::ffi::c_double = 0.;
    let mut u2A: ::core::ffi::c_double = 0.;
    let mut v2A: ::core::ffi::c_double = 0.;
    let mut uvA: ::core::ffi::c_double = 0.;
    let mut vuA: ::core::ffi::c_double = 0.;
    let mut u2B: ::core::ffi::c_double = 0.;
    let mut v2B: ::core::ffi::c_double = 0.;
    let mut uvB: ::core::ffi::c_double = 0.;
    let mut vuB: ::core::ffi::c_double = 0.;
    let mut u2C: ::core::ffi::c_double = 0.;
    let mut v2C: ::core::ffi::c_double = 0.;
    let mut uvC: ::core::ffi::c_double = 0.;
    let mut vuC: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-14f64;
    let mut x_cut: ::core::ffi::c_double = 30.0f64;
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut koU: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut koL: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut S1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IH0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IH1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IH2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut CDM0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut CDM1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut CDM2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut CDM3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EDM0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EDM1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EDM2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EDM3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iDM0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iDM1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD_CDM1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut MPI_CDM1_flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut all_knum: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut parallel_mode: ::core::ffi::c_int = 0;
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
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
    let mut time14: ::core::ffi::c_double = 0.;
    let mut time15: ::core::ffi::c_double = 0.;
    let mut time16: ::core::ffi::c_double = 0.;
    let mut time17: ::core::ffi::c_double = 0.;
    let mut time18: ::core::ffi::c_double = 0.;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    dtime(&raw mut TStime);
    if myid0 == Host_ID {
        'port_c_scope_34234: {
            printf(
                b"Generalized Bloch Theorem is included with q1 = %lf, q2 = %lf, q3 = %lf\0"
                    as *const u8 as *const ::core::ffi::c_char,
                CGlobals::q1_GB,
                CGlobals::q2_GB,
                CGlobals::q3_GB,
            );
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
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
    time14 = 0.0f64;
    time15 = 0.0f64;
    time16 = 0.0f64;
    time17 = 0.0f64;
    time18 = 0.0f64;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11440: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_34148: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = 2 as ::core::ffi::c_int * n + 2 as ::core::ffi::c_int;
    TZ = 0.0f64;
    'port_c_scope_11443: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_34106: {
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
    VecFkw = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    VecFkwE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    H = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11451: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_34001: {
                let fresh0 = &raw mut *H.offset(j as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    C = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11453: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_33962: {
                let fresh1 = &raw mut *C.offset(j as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    KGrids1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(knum_i as size_t),
    ) as *mut ::core::ffi::c_double;
    KGrids2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(knum_j as size_t),
    ) as *mut ::core::ffi::c_double;
    KGrids3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(knum_k as size_t),
    ) as *mut ::core::ffi::c_double;
    k_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(knum_i as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_11458: {
        i = 0 as ::core::ffi::c_int;
        while i < knum_i {
            'port_c_scope_33857: {
                let fresh2 = &raw mut *k_op.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(knum_j as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_33859: {
                    j = 0 as ::core::ffi::c_int;
                    while j < knum_j {
                        'port_c_scope_33863: {
                            let fresh3 = &raw mut *(*k_op.offset(i as isize)).offset(j as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(knum_k as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    order_GA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    MPI_CommWD_CDM1 =
        malloc((::core::mem::size_of::<MPI_Comm>() as size_t).wrapping_mul(numprocs0 as size_t))
            as *mut MPI_Comm;
    MPI_CDM1_flag = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_11466: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs0 {
            *MPI_CDM1_flag.offset(i as isize) = 0 as ::core::ffi::c_int;
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    koU = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    koL = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    if firsttime != 0 {
        'port_c_scope_33490: {
            PrintMemory(
                b"Band_DFT: ko\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(n2 as usize)
                    as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: koU\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(n2 as usize)
                    as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: koL\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(n2 as usize)
                    as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: H\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize)
                    .wrapping_mul(n2 as usize)
                    .wrapping_mul(n2 as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: SU\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize)
                    .wrapping_mul(n2 as usize)
                    .wrapping_mul(n2 as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: SL\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize)
                    .wrapping_mul(n2 as usize)
                    .wrapping_mul(n2 as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: C\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize)
                    .wrapping_mul(n2 as usize)
                    .wrapping_mul(n2 as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: M1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(n2 as usize)
                    as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: EIGEN\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[27 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[28 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[29 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(n2 as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Band_DFT: ko_op\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(knum_i as usize)
                    .wrapping_mul(knum_j as usize)
                    .wrapping_mul(knum_k as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    if CGlobals::way_of_kpoint == 1 as ::core::ffi::c_int {
        'port_c_scope_32415: {
            snum_i = knum_i as ::core::ffi::c_double;
            snum_j = knum_j as ::core::ffi::c_double;
            snum_k = knum_k as ::core::ffi::c_double;
            'port_c_scope_32620: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_33414: {
                        if knum_i == 1 as ::core::ffi::c_int {
                            'port_c_scope_33426: {
                                k1 = 0.0f64;
                            }
                        } else {
                            'port_c_scope_33427: {
                                k1 = -0.5f64
                                    + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                        / (2.0f64 * snum_i)
                                    + Shift_K_Point;
                            }
                        }
                        *KGrids1.offset(i as isize) = k1;
                    }
                    i += 1;
                }
            }
            'port_c_scope_32621: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_j {
                    'port_c_scope_33359: {
                        if knum_j == 1 as ::core::ffi::c_int {
                            'port_c_scope_33371: {
                                k1 = 0.0f64;
                            }
                        } else {
                            'port_c_scope_33372: {
                                k1 = -0.5f64
                                    + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                        / (2.0f64 * snum_j)
                                    - Shift_K_Point;
                            }
                        }
                        *KGrids2.offset(i as isize) = k1;
                    }
                    i += 1;
                }
            }
            'port_c_scope_32622: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_k {
                    'port_c_scope_33301: {
                        if knum_k == 1 as ::core::ffi::c_int {
                            'port_c_scope_33313: {
                                k1 = 0.0f64;
                            }
                        } else {
                            'port_c_scope_33314: {
                                k1 = -0.5f64
                                    + (2.0f64 * i as ::core::ffi::c_double + 1.0f64)
                                        / (2.0f64 * snum_k)
                                    + 2.0f64 * Shift_K_Point;
                            }
                        }
                        *KGrids3.offset(i as isize) = k1;
                    }
                    i += 1;
                }
            }
            if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_33173: {
                    printf(b" KGrids1: \0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_33175: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_i - 1 as ::core::ffi::c_int {
                            printf(
                                b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char,
                                *KGrids1.offset(i as isize),
                            );
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(b" KGrids2: \0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_33178: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_j - 1 as ::core::ffi::c_int {
                            printf(
                                b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char,
                                *KGrids2.offset(i as isize),
                            );
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(b" KGrids3: \0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_33181: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= knum_k - 1 as ::core::ffi::c_int {
                            printf(
                                b"%9.5f \0" as *const u8 as *const ::core::ffi::c_char,
                                *KGrids3.offset(i as isize),
                            );
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            }
            'port_c_scope_32624: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_33120: {
                        'port_c_scope_33121: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_33125: {
                                    'port_c_scope_33126: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_33130: {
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
            'port_c_scope_32625: {
                i = 0 as ::core::ffi::c_int;
                while i <= knum_i - 1 as ::core::ffi::c_int {
                    'port_c_scope_32951: {
                        'port_c_scope_32952: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= knum_j - 1 as ::core::ffi::c_int {
                                'port_c_scope_32956: {
                                    'port_c_scope_32957: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= knum_k - 1 as ::core::ffi::c_int {
                                            'port_c_scope_32961: {
                                                if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_32964: {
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
                                                            'port_c_scope_32968: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_32969: {
                                                                *(*(*k_op.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                                *(*(*k_op.offset(ii as isize))
                                                                    .offset(ij as isize))
                                                                .offset(ik as isize) =
                                                                    1 as ::core::ffi::c_int;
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
            'port_c_scope_32627: {
                i = 0 as ::core::ffi::c_int;
                while i < knum_i {
                    'port_c_scope_32889: {
                        'port_c_scope_32890: {
                            j = 0 as ::core::ffi::c_int;
                            while j < knum_j {
                                'port_c_scope_32894: {
                                    'port_c_scope_32895: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < knum_k {
                                            'port_c_scope_32899: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_32902: {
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
            T_KGrids1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_KGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_k_op = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            T_k_ID = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            EIGEN = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_32634: {
                j = 0 as ::core::ffi::c_int;
                while j < T_knum {
                    'port_c_scope_32771: {
                        let fresh4 = &raw mut *EIGEN.offset(j as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(n2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_32773: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n2 {
                                *(*EIGEN.offset(j as isize)).offset(i as isize) = 1.0e+5f64;
                                i += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_32636: {
                i = 0 as ::core::ffi::c_int;
                while i <= knum_i - 1 as ::core::ffi::c_int {
                    'port_c_scope_32640: {
                        'port_c_scope_32641: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= knum_j - 1 as ::core::ffi::c_int {
                                'port_c_scope_32645: {
                                    'port_c_scope_32646: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= knum_k - 1 as ::core::ffi::c_int {
                                            'port_c_scope_32650: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_32653: {
                                                        *T_KGrids1.offset(T_knum as isize) =
                                                            *KGrids1.offset(i as isize);
                                                        *T_KGrids2.offset(T_knum as isize) =
                                                            *KGrids2.offset(j as isize);
                                                        *T_KGrids3.offset(T_knum as isize) =
                                                            *KGrids3.offset(k as isize);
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
        }
    } else if CGlobals::way_of_kpoint == 2 as ::core::ffi::c_int {
        'port_c_scope_32418: {
            T_knum = CGlobals::num_non_eq_kpt;
            T_KGrids1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_KGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            T_k_op = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            T_k_ID = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            EIGEN = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(T_knum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_32426: {
                j = 0 as ::core::ffi::c_int;
                while j < T_knum {
                    'port_c_scope_32495: {
                        let fresh5 = &raw mut *EIGEN.offset(j as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(n2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_32497: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n2 {
                                *(*EIGEN.offset(j as isize)).offset(i as isize) = 1.0e+5f64;
                                i += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            'port_c_scope_32427: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_32431: {
                        *T_KGrids1.offset(k as isize) = *CGlobals::NE_KGrids1.offset(k as isize);
                        *T_KGrids2.offset(k as isize) = *CGlobals::NE_KGrids2.offset(k as isize);
                        *T_KGrids3.offset(k as isize) = *CGlobals::NE_KGrids3.offset(k as isize);
                        *T_k_op.offset(k as isize) = *CGlobals::NE_T_k_op.offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    }
    sum_weights = 0.0f64;
    'port_c_scope_11474: {
        k = 0 as ::core::ffi::c_int;
        while k < T_knum {
            'port_c_scope_32392: {
                sum_weights += *T_k_op.offset(k as isize) as ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    if numprocs0 < T_knum {
        'port_c_scope_32029: {
            parallel_mode = 0 as ::core::ffi::c_int;
            'port_c_scope_32199: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_32282: {
                        tmp = T_knum as ::core::ffi::c_double / numprocs0 as ::core::ffi::c_double;
                        S_knum = (ID as ::core::ffi::c_double * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int;
                        E_knum = ((ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        if ID == numprocs0 - 1 as ::core::ffi::c_int {
                            E_knum = T_knum - 1 as ::core::ffi::c_int;
                        }
                        if E_knum < 0 as ::core::ffi::c_int {
                            E_knum = 0 as ::core::ffi::c_int;
                        }
                        'port_c_scope_32288: {
                            k = S_knum;
                            while k <= E_knum {
                                'port_c_scope_32292: {
                                    *T_k_ID.offset(k as isize) = ID;
                                }
                                k += 1;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tmp = T_knum as ::core::ffi::c_double / numprocs0 as ::core::ffi::c_double;
            S_knum = (myid0 as ::core::ffi::c_double * (tmp + 1.0e-12f64)) as ::core::ffi::c_int;
            E_knum = ((myid0 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                * (tmp + 1.0e-12f64)) as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int;
            if myid0 == numprocs0 - 1 as ::core::ffi::c_int {
                E_knum = T_knum - 1 as ::core::ffi::c_int;
            }
            if E_knum < 0 as ::core::ffi::c_int {
                E_knum = 0 as ::core::ffi::c_int;
            }
            num_kloop0 = E_knum - S_knum + 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_32030: {
            parallel_mode = 1 as ::core::ffi::c_int;
            num_kloop0 = 1 as ::core::ffi::c_int;
            Num_Comm_World1 = T_knum;
            NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            NPROCS_WD1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World_StartID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            MPI_CommWD1 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid0,
                numprocs0,
                Num_Comm_World1,
                &raw mut myworld1,
                MPI_CommWD1,
                NPROCS_ID1,
                Comm_World1,
                NPROCS_WD1,
                Comm_World_StartID1,
            );
            MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
            MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
            S_knum = myworld1;
            'port_c_scope_32043: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_32047: {
                        *T_k_ID.offset(k as isize) = *Comm_World_StartID1.offset(k as isize);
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
        MPI_INT,
        MPI_PROD,
        CGlobals::mpi_comm_level1,
    );
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_31330: {
            stat_send = malloc(
                (::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs1 as size_t),
            ) as *mut MPI_Status;
            request_send = malloc(
                (::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs1 as size_t),
            ) as *mut MPI_Request;
            request_recv = malloc(
                (::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs1 as size_t),
            ) as *mut MPI_Request;
            is1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            ie1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            is12 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            ie12 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            if numprocs1 <= n {
                'port_c_scope_31750: {
                    av_num = n as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
                    'port_c_scope_31819: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs1 {
                            'port_c_scope_31841: {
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
                'port_c_scope_31751: {
                    'port_c_scope_31752: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < n {
                            'port_c_scope_31787: {
                                *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                            }
                            ID += 1;
                        }
                    }
                    'port_c_scope_31753: {
                        ID = n;
                        while ID < numprocs1 {
                            'port_c_scope_31757: {
                                *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                            }
                            ID += 1;
                        }
                    }
                }
            }
            'port_c_scope_31341: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_31708: {
                        *is12.offset(ID as isize) = 2 as ::core::ffi::c_int
                            * *is1.offset(ID as isize)
                            - 1 as ::core::ffi::c_int;
                        *ie12.offset(ID as isize) =
                            2 as ::core::ffi::c_int * *ie1.offset(ID as isize);
                    }
                    ID += 1;
                }
            }
            if numprocs1 <= MaxN {
                'port_c_scope_31556: {
                    av_num = MaxN as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
                    'port_c_scope_31625: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < numprocs1 {
                            'port_c_scope_31647: {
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
                'port_c_scope_31557: {
                    'port_c_scope_31558: {
                        ID = 0 as ::core::ffi::c_int;
                        while ID < MaxN {
                            'port_c_scope_31593: {
                                *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                            }
                            ID += 1;
                        }
                    }
                    'port_c_scope_31559: {
                        ID = MaxN;
                        while ID < numprocs1 {
                            'port_c_scope_31563: {
                                *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                *ie2.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                            }
                            ID += 1;
                        }
                    }
                }
            }
            'port_c_scope_31343: {
                let mut new_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
                let mut old_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
                let mut new_ranks: *mut ::core::ffi::c_int =
                    ::core::ptr::null_mut::<::core::ffi::c_int>();
                new_ranks = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(T_knum as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_31347: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs0 {
                        'port_c_scope_31359: {
                            'port_c_scope_31360: {
                                i = 0 as ::core::ffi::c_int;
                                while i < T_knum {
                                    'port_c_scope_31511: {
                                        if *Comm_World_StartID1.offset(i as isize) <= ID {
                                            'port_c_scope_31514: {
                                                ks = i;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            *new_ranks.offset(0 as ::core::ffi::c_int as isize) = ID;
                            if myid0 == ID {
                                *MPI_CDM1_flag.offset(ID as isize) = 1 as ::core::ffi::c_int;
                            }
                            'port_c_scope_31363: {
                                i = ks + 1 as ::core::ffi::c_int;
                                while i < T_knum + ks {
                                    'port_c_scope_31414: {
                                        i0 = i % T_knum;
                                        ID0 = *Comm_World_StartID1.offset(i0 as isize)
                                            + ID % *NPROCS_WD1.offset(i0 as isize);
                                        *new_ranks.offset((i - ks) as isize) = ID0;
                                        if myid0 == ID0 {
                                            *MPI_CDM1_flag.offset(ID as isize) =
                                                1 as ::core::ffi::c_int;
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            MPI_Comm_group(CGlobals::mpi_comm_level1, &raw mut old_group);
                            MPI_Group_incl(
                                old_group,
                                T_knum,
                                new_ranks as *const ::core::ffi::c_int,
                                &raw mut new_group,
                            );
                            MPI_Comm_create(
                                CGlobals::mpi_comm_level1,
                                new_group,
                                MPI_CommWD_CDM1.offset(ID as isize) as *mut MPI_Comm,
                            );
                            MPI_Group_free(&raw mut new_group);
                        }
                        ID += 1;
                    }
                }
                free(new_ranks as *mut ::core::ffi::c_void);
            }
        }
    }
    dtime(&raw mut Stime);
    size_H1 = Get_OneD_HS_Col(
        0 as ::core::ffi::c_int,
        CntOLP,
        &raw mut tmp,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    S1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    IH0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    IH1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    IH2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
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
        *nh.offset(0 as ::core::ffi::c_int as isize),
        RH0,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        *nh.offset(1 as ::core::ffi::c_int as isize),
        RH1,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        *nh.offset(2 as ::core::ffi::c_int as isize),
        RH2,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        *nh.offset(3 as ::core::ffi::c_int as isize),
        RH3,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
        && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_31006: {}
    } else {
        'port_c_scope_31007: {
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *ImNL.offset(0 as ::core::ffi::c_int as isize),
                IH0,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *ImNL.offset(1 as ::core::ffi::c_int as isize),
                IH1,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *ImNL.offset(2 as ::core::ffi::c_int as isize),
                IH2,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
        }
    }
    CDM0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CDM1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CDM2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CDM3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    EDM0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    EDM1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    EDM2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    EDM3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    iDM0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    iDM1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    dtime(&raw mut Etime);
    time1 += Etime - Stime;
    dtime(&raw mut SiloopTime);
    'port_c_scope_11507: {
        kloop0 = 0 as ::core::ffi::c_int;
        while kloop0 < num_kloop0 {
            'port_c_scope_25239: {
                dtime(&raw mut Stime);
                kloop = S_knum + kloop0;
                k1 = *T_KGrids1.offset(kloop as isize);
                k2 = *T_KGrids2.offset(kloop as isize);
                k3 = *T_KGrids3.offset(kloop as isize);
                if SCF_iter == 1 as ::core::ffi::c_int
                    || CGlobals::rediagonalize_flag_overlap_matrix == 1 as ::core::ffi::c_int
                    || all_knum != 1 as ::core::ffi::c_int
                {
                    'port_c_scope_30761: {
                        'port_c_scope_30762: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_30766: {
                                    'port_c_scope_30767: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_30771: {
                                                *(*SU.offset(i as isize)).offset(j as isize) =
                                                    Complex(0.0f64, 0.0f64);
                                                *(*SL.offset(i as isize)).offset(j as isize) =
                                                    Complex(0.0f64, 0.0f64);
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
                'port_c_scope_25246: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_30718: {
                            'port_c_scope_30719: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_30723: {
                                        *(*H.offset(i as isize)).offset(j as isize) =
                                            Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_29332: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_30042: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_30046: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_30051: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_30055: {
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
                                                qRn = CGlobals::q1_GB * l1 as ::core::ffi::c_double
                                                    + CGlobals::q2_GB * l2 as ::core::ffi::c_double
                                                    + CGlobals::q3_GB * l3 as ::core::ffi::c_double;
                                                si1 = sin(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                co1 = cos(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                si2 = sin(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                co2 = cos(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                'port_c_scope_30070: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_30074: {
                                                            'port_c_scope_30075: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_30224: {
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .r += co1 * *RH0.offset(k as isize);
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .i += si1 * *RH0.offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co2
                                                                            * *RH1
                                                                                .offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si2
                                                                            * *RH1
                                                                                .offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co1
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            - si1
                                                                                * *RH3.offset(
                                                                                    k as isize,
                                                                                );
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si1
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            + co1
                                                                                * *RH3.offset(
                                                                                    k as isize,
                                                                                );
                                                                        k += 1;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                            if SCF_iter == 1 as ::core::ffi::c_int
                                                                || CGlobals::rediagonalize_flag_overlap_matrix
                                                                    == 1 as ::core::ffi::c_int
                                                                || all_knum
                                                                    != 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_30078: {
                                                                    k -= tnoB;
                                                                    'port_c_scope_30080: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tnoB {
                                                                            'port_c_scope_30084: {
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co2
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si2
                                                                                    * *S1.offset(
                                                                                        k as isize,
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
                                            }
                                            LB_AN += 1;
                                        }
                                    }
                                }
                                AN += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_29333: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_29335: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_29339: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_29344: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_29348: {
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
                                                qRn = CGlobals::q1_GB * l1 as ::core::ffi::c_double
                                                    + CGlobals::q2_GB * l2 as ::core::ffi::c_double
                                                    + CGlobals::q3_GB * l3 as ::core::ffi::c_double;
                                                si1 = sin(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                co1 = cos(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                si2 = sin(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                co2 = cos(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                'port_c_scope_29363: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_29367: {
                                                            'port_c_scope_29368: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_29517: {
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .r
                                                                            += co1 * *RH0.offset(k as isize)
                                                                                - si1 * *IH0.offset(k as isize);
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .i
                                                                            += si1 * *RH0.offset(k as isize)
                                                                                + co1 * *IH0.offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co2
                                                                            * *RH1
                                                                                .offset(k as isize)
                                                                            - si2
                                                                                * *IH1.offset(
                                                                                    k as isize,
                                                                                );
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si2
                                                                            * *RH1
                                                                                .offset(k as isize)
                                                                            + co2
                                                                                * *IH1.offset(
                                                                                    k as isize,
                                                                                );
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co1
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            - si1
                                                                                * (*RH3.offset(
                                                                                    k as isize,
                                                                                ) + *IH2
                                                                                    .offset(
                                                                                        k as isize,
                                                                                    ));
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si1
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            + co1
                                                                                * (*RH3.offset(
                                                                                    k as isize,
                                                                                ) + *IH2
                                                                                    .offset(
                                                                                        k as isize,
                                                                                    ));
                                                                        k += 1;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                            if SCF_iter == 1 as ::core::ffi::c_int
                                                                || CGlobals::rediagonalize_flag_overlap_matrix
                                                                    == 1 as ::core::ffi::c_int
                                                                || all_knum
                                                                    != 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_29371: {
                                                                    k -= tnoB;
                                                                    'port_c_scope_29373: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tnoB {
                                                                            'port_c_scope_29377: {
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co2
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si2
                                                                                    * *S1.offset(
                                                                                        k as isize,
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
                                            }
                                            LB_AN += 1;
                                        }
                                    }
                                }
                                AN += 1;
                            }
                        }
                    }
                }
                'port_c_scope_25248: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_29250: {
                            'port_c_scope_29251: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_29255: {
                                        (*(*H.offset((j + n) as isize)).offset(i as isize)).r =
                                            (*(*H.offset(i as isize)).offset((j + n) as isize)).r;
                                        (*(*H.offset((j + n) as isize)).offset(i as isize)).i =
                                            -(*(*H.offset(i as isize)).offset((j + n) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                dtime(&raw mut Etime);
                time2 += Etime - Stime;
                dtime(&raw mut Stime);
                if parallel_mode == 0 as ::core::ffi::c_int {
                    'port_c_scope_29151: {
                        EigenBand_lapack(SU, koU, n, n, 1 as ::core::ffi::c_int);
                        EigenBand_lapack(SL, koL, n, n, 1 as ::core::ffi::c_int);
                    }
                } else if SCF_iter == 1 as ::core::ffi::c_int || all_knum != 1 as ::core::ffi::c_int
                {
                    'port_c_scope_29154: {
                        Eigen_PHH(
                            *MPI_CommWD1.offset(myworld1 as isize),
                            SU,
                            koU,
                            n,
                            n,
                            1 as ::core::ffi::c_int,
                        );
                        Eigen_PHH(
                            *MPI_CommWD1.offset(myworld1 as isize),
                            SL,
                            koL,
                            n,
                            n,
                            1 as ::core::ffi::c_int,
                        );
                    }
                }
                dtime(&raw mut Etime);
                time3 += Etime - Stime;
                if SCF_iter == 1 as ::core::ffi::c_int
                    || CGlobals::rediagonalize_flag_overlap_matrix == 1 as ::core::ffi::c_int
                    || all_knum != 1 as ::core::ffi::c_int
                {
                    'port_c_scope_28781: {
                        if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                            'port_c_scope_29052: {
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
                                'port_c_scope_29054: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_29058: {
                                            printf(
                                                b"  Eigenvalues of Up-OLP  %2d  %15.12f\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i,
                                                *koU.offset(i as isize),
                                            );
                                            printf(
                                                b"  Eigenvalues of Down-OLP  %2d  %15.12f\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i,
                                                *koL.offset(i as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                        'port_c_scope_28783: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_28982: {
                                    if *koU.offset(l as isize) < 0.0f64 {
                                        *koU.offset(l as isize) = 1.0e-14f64;
                                    }
                                    *koSU.offset(l as isize) = *koU.offset(l as isize);
                                    if *koL.offset(l as isize) < 0.0f64 {
                                        *koL.offset(l as isize) = 1.0e-14f64;
                                    }
                                    *koSL.offset(l as isize) = *koL.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                        'port_c_scope_28784: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_28934: {
                                    *koU.offset(l as isize) =
                                        1.0f64 / sqrt(*koU.offset(l as isize));
                                    *koL.offset(l as isize) =
                                        1.0f64 / sqrt(*koL.offset(l as isize));
                                }
                                l += 1;
                            }
                        }
                        'port_c_scope_28785: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_28789: {
                                    'port_c_scope_28790: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_28794: {
                                                (*(*SU.offset(i1 as isize)).offset(j1 as isize))
                                                    .r = (*(*SU.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r * *koU.offset(j1 as isize);
                                                (*(*SU.offset(i1 as isize)).offset(j1 as isize))
                                                    .i = (*(*SU.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i * *koU.offset(j1 as isize);
                                                (*(*SL.offset(i1 as isize)).offset(j1 as isize))
                                                    .r = (*(*SL.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r * *koL.offset(j1 as isize);
                                                (*(*SL.offset(i1 as isize)).offset(j1 as isize))
                                                    .i = (*(*SL.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i * *koL.offset(j1 as isize);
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
                'port_c_scope_25256: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_28651: {
                            'port_c_scope_28652: {
                                j1 = i1 + 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_28656: {
                                        Ctmp1 = *(*SU.offset(i1 as isize)).offset(j1 as isize);
                                        Ctmp2 = *(*SU.offset(j1 as isize)).offset(i1 as isize);
                                        *(*SU.offset(i1 as isize)).offset(j1 as isize) = Ctmp2;
                                        *(*SU.offset(j1 as isize)).offset(i1 as isize) = Ctmp1;
                                        Ctmp1 = *(*SL.offset(i1 as isize)).offset(j1 as isize);
                                        Ctmp2 = *(*SL.offset(j1 as isize)).offset(i1 as isize);
                                        *(*SL.offset(i1 as isize)).offset(j1 as isize) = Ctmp2;
                                        *(*SL.offset(j1 as isize)).offset(i1 as isize) = Ctmp1;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                if all_knum == 1 as ::core::ffi::c_int {
                    'port_c_scope_26441: {
                        dtime(&raw mut Stime);
                        crate::port_openmp::parallel(&|| {
                            // Original C1026 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r0: ::core::ffi::c_double = 0.;
                            let mut sum_i0: ::core::ffi::c_double = 0.;
                            let mut sum_r1: ::core::ffi::c_double = 0.;
                            let mut sum_i1: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            'port_c_scope_27526: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_28274: {
                                    i1 = 1 as ::core::ffi::c_int + OMPID;
                                    while i1 <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_28278: {
                                            'port_c_scope_28279: {
                                                j1 = *is1.offset(myid1 as isize);
                                                while j1 <= *ie1.offset(myid1 as isize) {
                                                    'port_c_scope_28283: {
                                                        sum_r0 = 0.0f64;
                                                        sum_i0 = 0.0f64;
                                                        sum_r1 = 0.0f64;
                                                        sum_i1 = 0.0f64;
                                                        'port_c_scope_28288: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_28360: {
                                                                    sum_r0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .r * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .i * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .r * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .i * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum_r0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sum_i0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum_r1;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sum_i1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += Nthrds;
                                    }
                                }
                            }
                        });
                        dtime(&raw mut Etime);
                        time4 += Etime - Stime;
                        dtime(&raw mut Stime);
                        crate::port_openmp::parallel(&|| {
                            // Original C1071 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r00: ::core::ffi::c_double = 0.;
                            let mut sum_i00: ::core::ffi::c_double = 0.;
                            let mut sum_r01: ::core::ffi::c_double = 0.;
                            let mut sum_i01: ::core::ffi::c_double = 0.;
                            let mut sum_r10: ::core::ffi::c_double = 0.;
                            let mut sum_i10: ::core::ffi::c_double = 0.;
                            let mut sum_r11: ::core::ffi::c_double = 0.;
                            let mut sum_i11: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            let mut jj1: ::core::ffi::c_int = 0;
                            let mut jj2: ::core::ffi::c_int = 0;
                            'port_c_scope_27530: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_27578: {
                                    j1 = *is1.offset(myid1 as isize) + OMPID;
                                    while j1 <= *ie1.offset(myid1 as isize) {
                                        'port_c_scope_27582: {
                                            'port_c_scope_27583: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_27587: {
                                                        sum_r00 = 0.0f64;
                                                        sum_i00 = 0.0f64;
                                                        sum_r01 = 0.0f64;
                                                        sum_i01 = 0.0f64;
                                                        sum_r10 = 0.0f64;
                                                        sum_i10 = 0.0f64;
                                                        sum_r11 = 0.0f64;
                                                        sum_i11 = 0.0f64;
                                                        jj1 = 2 as ::core::ffi::c_int * j1
                                                            - 1 as ::core::ffi::c_int;
                                                        jj2 = 2 as ::core::ffi::c_int * j1;
                                                        'port_c_scope_27598: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_27738: {
                                                                    sum_r00 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .r + (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i00 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .i - (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r01 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r + (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i;
                                                                    sum_i01 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i - (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r;
                                                                    sum_r10 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .r + (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i10 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .i - (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r11 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r + (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i;
                                                                    sum_i11 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i - (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .r = sum_r00;
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .i = sum_i00;
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .r = sum_r01;
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .i = sum_i01;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .r = sum_r10;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .i = sum_i10;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .r = sum_r11;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .i = sum_i11;
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                        j1 += Nthrds;
                                    }
                                }
                            }
                        });
                        BroadCast_ComplexMatrix(
                            *MPI_CommWD1.offset(myworld1 as isize),
                            H,
                            2 as ::core::ffi::c_int * n,
                            is12,
                            ie12,
                            myid1,
                            numprocs1,
                            stat_send,
                            request_send,
                            request_recv,
                        );
                        dtime(&raw mut Etime);
                        time5 += Etime - Stime;
                    }
                } else {
                    'port_c_scope_26442: {
                        dtime(&raw mut Stime);
                        crate::port_openmp::parallel(&|| {
                            // Original C1146 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r0: ::core::ffi::c_double = 0.;
                            let mut sum_i0: ::core::ffi::c_double = 0.;
                            let mut sum_r1: ::core::ffi::c_double = 0.;
                            let mut sum_i1: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            'port_c_scope_26444: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_27163: {
                                    i1 = 1 as ::core::ffi::c_int + OMPID;
                                    while i1 <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_27167: {
                                            'port_c_scope_27168: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= n {
                                                    'port_c_scope_27172: {
                                                        sum_r0 = 0.0f64;
                                                        sum_i0 = 0.0f64;
                                                        sum_r1 = 0.0f64;
                                                        sum_i1 = 0.0f64;
                                                        'port_c_scope_27177: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_27249: {
                                                                    sum_r0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .r * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .i * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .r * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .i * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum_r0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sum_i0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum_r1;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sum_i1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += Nthrds;
                                    }
                                }
                            }
                        });
                        dtime(&raw mut Etime);
                        time6 += Etime - Stime;
                        dtime(&raw mut Stime);
                        crate::port_openmp::parallel(&|| {
                            // Original C1189 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r00: ::core::ffi::c_double = 0.;
                            let mut sum_i00: ::core::ffi::c_double = 0.;
                            let mut sum_r01: ::core::ffi::c_double = 0.;
                            let mut sum_i01: ::core::ffi::c_double = 0.;
                            let mut sum_r10: ::core::ffi::c_double = 0.;
                            let mut sum_i10: ::core::ffi::c_double = 0.;
                            let mut sum_r11: ::core::ffi::c_double = 0.;
                            let mut sum_i11: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            let mut jj1: ::core::ffi::c_int = 0;
                            let mut jj2: ::core::ffi::c_int = 0;
                            'port_c_scope_26448: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_26466: {
                                    j1 = 1 as ::core::ffi::c_int + OMPID;
                                    while j1 <= n {
                                        'port_c_scope_26470: {
                                            'port_c_scope_26471: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_26475: {
                                                        sum_r00 = 0.0f64;
                                                        sum_i00 = 0.0f64;
                                                        sum_r01 = 0.0f64;
                                                        sum_i01 = 0.0f64;
                                                        sum_r10 = 0.0f64;
                                                        sum_i10 = 0.0f64;
                                                        sum_r11 = 0.0f64;
                                                        sum_i11 = 0.0f64;
                                                        jj1 = 2 as ::core::ffi::c_int * j1
                                                            - 1 as ::core::ffi::c_int;
                                                        jj2 = 2 as ::core::ffi::c_int * j1;
                                                        'port_c_scope_26486: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_26636: {
                                                                    sum_r00 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .r + (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i00 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .i - (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r01 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r + (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i;
                                                                    sum_i01 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i - (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r;
                                                                    sum_r10 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .r + (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i10 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .i - (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r11 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r + (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i;
                                                                    sum_i11 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i - (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .r = sum_r00;
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .i = sum_i00;
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .r = sum_r01;
                                                        (*(*H.offset(jj1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .i = sum_i01;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .r = sum_r10;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .i = sum_i10;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .r = sum_r11;
                                                        (*(*H.offset(jj2 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .i = sum_i11;
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                        j1 += Nthrds;
                                    }
                                }
                            }
                        });
                        dtime(&raw mut Etime);
                        time7 += Etime - Stime;
                    }
                }
                'port_c_scope_25258: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_26368: {
                            'port_c_scope_26369: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_26373: {
                                        (*(*C.offset(j1 as isize)).offset(i1 as isize)).r =
                                            (*(*H.offset(i1 as isize)).offset(j1 as isize)).r;
                                        (*(*C.offset(j1 as isize)).offset(i1 as isize)).i =
                                            (*(*H.offset(i1 as isize)).offset(j1 as isize)).i;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                EV_cut0 = Threshold_OLP_Eigen;
                'port_c_scope_25260: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_26103: {
                            if *koSU.offset(i1 as isize) < EV_cut0 {
                                'port_c_scope_26308: {
                                    (*(*C.offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r +=
                                        pow(*koSU.offset(i1 as isize) / EV_cut0, -2.0f64) - 1.0f64;
                                }
                            }
                            if *koSL.offset(i1 as isize) < EV_cut0 {
                                'port_c_scope_26265: {
                                    (*(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize))
                                    .r +=
                                        pow(*koSL.offset(i1 as isize) / EV_cut0, -2.0f64) - 1.0f64;
                                }
                            }
                            if 1.0e+3f64
                                < (*(*C.offset(
                                    (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(
                                    (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r
                            {
                                'port_c_scope_26108: {
                                    'port_c_scope_26109: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_26157: {
                                                *(*C.offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(j1 as isize) = Complex(0.0f64, 0.0f64);
                                                *(*C.offset(j1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ) = Complex(0.0f64, 0.0f64);
                                                *(*C.offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ))
                                                .offset(j1 as isize) = Complex(0.0f64, 0.0f64);
                                                *(*C.offset(j1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ) = Complex(0.0f64, 0.0f64);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                    *(*C.offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = Complex(1.0e+4f64, 0.0f64);
                                    *(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize) =
                                        Complex(1.0e+4f64, 0.0f64);
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                dtime(&raw mut Stime);
                n1 = 2 as ::core::ffi::c_int * n;
                if parallel_mode == 0 as ::core::ffi::c_int {
                    'port_c_scope_26047: {
                        EigenBand_lapack(C, ko, 2 as ::core::ffi::c_int * n, MaxN, all_knum);
                    }
                } else {
                    'port_c_scope_26048: {
                        Eigen_PHH(
                            *MPI_CommWD1.offset(myworld1 as isize),
                            C,
                            ko,
                            2 as ::core::ffi::c_int * n,
                            MaxN,
                            0 as ::core::ffi::c_int,
                        );
                    }
                }
                dtime(&raw mut Etime);
                time8 += Etime - Stime;
                'port_c_scope_25266: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= MaxN {
                        *(*EIGEN.offset(kloop as isize)).offset(l as isize) =
                            *ko.offset(l as isize);
                        l += 1;
                    }
                }
                if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                    && 0 as ::core::ffi::c_int <= kloop
                {
                    'port_c_scope_25940: {
                        printf(
                            b" myid0=%2d  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid0,
                            kloop,
                            *T_KGrids1.offset(kloop as isize),
                            *T_KGrids2.offset(kloop as isize),
                            *T_KGrids3.offset(kloop as isize),
                        );
                        'port_c_scope_25942: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_25946: {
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
                if all_knum == 1 as ::core::ffi::c_int {
                    'port_c_scope_25270: {
                        dtime(&raw mut Stime);
                        'port_c_scope_25272: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_25877: {
                                    'port_c_scope_25878: {
                                        j1 = *is2.offset(myid1 as isize);
                                        while j1 <= *ie2.offset(myid1 as isize) {
                                            'port_c_scope_25882: {
                                                *(*H.offset(j1 as isize)).offset(i1 as isize) =
                                                    *(*C.offset(i1 as isize)).offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_25273: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_25745: {
                                    'port_c_scope_25746: {
                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_25750: {
                                                Ctmp1 =
                                                    *(*SU.offset(i1 as isize)).offset(j1 as isize);
                                                Ctmp2 =
                                                    *(*SU.offset(j1 as isize)).offset(i1 as isize);
                                                *(*SU.offset(i1 as isize)).offset(j1 as isize) =
                                                    Ctmp2;
                                                *(*SU.offset(j1 as isize)).offset(i1 as isize) =
                                                    Ctmp1;
                                                Ctmp1 =
                                                    *(*SL.offset(i1 as isize)).offset(j1 as isize);
                                                Ctmp2 =
                                                    *(*SL.offset(j1 as isize)).offset(i1 as isize);
                                                *(*SL.offset(i1 as isize)).offset(j1 as isize) =
                                                    Ctmp2;
                                                *(*SL.offset(j1 as isize)).offset(i1 as isize) =
                                                    Ctmp1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        crate::port_openmp::parallel(&|| {
                            // Original C1347 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r0: ::core::ffi::c_double = 0.;
                            let mut sum_i0: ::core::ffi::c_double = 0.;
                            let mut sum_r1: ::core::ffi::c_double = 0.;
                            let mut sum_i1: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            let mut l1: ::core::ffi::c_int = 0;
                            'port_c_scope_25274: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_25386: {
                                    j1 = *is2.offset(myid1 as isize) + OMPID;
                                    while j1 <= *ie2.offset(myid1 as isize) {
                                        'port_c_scope_25390: {
                                            'port_c_scope_25391: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= n {
                                                    'port_c_scope_25395: {
                                                        sum_r0 = 0.0f64;
                                                        sum_i0 = 0.0f64;
                                                        sum_r1 = 0.0f64;
                                                        sum_i1 = 0.0f64;
                                                        l1 = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_25401: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_25467: {
                                                                    l1 += 1;
                                                                    sum_r0 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r - (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i;
                                                                    sum_i0 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i + (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r;
                                                                    l1 += 1;
                                                                    sum_r1 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r - (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i;
                                                                    sum_i1 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i + (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*H
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*C.offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                        .r = sum_r0;
                                                        (*(*C.offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                        .i = sum_i0;
                                                        (*(*C.offset(j1 as isize))
                                                            .offset((i1 + n) as isize))
                                                        .r = sum_r1;
                                                        (*(*C.offset(j1 as isize))
                                                            .offset((i1 + n) as isize))
                                                        .i = sum_i1;
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                        j1 += Nthrds;
                                    }
                                }
                            }
                        });
                        BroadCast_ComplexMatrix(
                            *MPI_CommWD1.offset(myworld1 as isize),
                            C,
                            2 as ::core::ffi::c_int * n,
                            is2,
                            ie2,
                            myid1,
                            numprocs1,
                            stat_send,
                            request_send,
                            request_recv,
                        );
                        'port_c_scope_25276: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= MaxN {
                                'port_c_scope_25294: {
                                    'port_c_scope_25295: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_25299: {
                                                *(*H.offset(j1 as isize)).offset(i1 as isize) =
                                                    *(*C.offset(i1 as isize)).offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        dtime(&raw mut Etime);
                        time9 += Etime - Stime;
                    }
                }
            }
            kloop0 += 1;
        }
    }
    dtime(&raw mut Stime);
    'port_c_scope_11509: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < T_knum {
            'port_c_scope_25183: {
                ID = *T_k_ID.offset(kloop as isize);
                MPI_Bcast(
                    (*EIGEN.offset(kloop as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    MaxN + 1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            kloop += 1;
        }
    }
    dtime(&raw mut Etime);
    time10 += Etime - Stime;
    dtime(&raw mut Stime);
    po = 0 as ::core::ffi::c_int;
    loop_num = 0 as ::core::ffi::c_int;
    ChemP_MAX = 10.0f64;
    ChemP_MIN = -10.0f64;
    loop {
        'port_c_scope_24976: {
            loop_num += 1;
            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
            Num_State = 0.0f64;
            'port_c_scope_24990: {
                kloop = 0 as ::core::ffi::c_int;
                while kloop < T_knum {
                    'port_c_scope_25044: {
                        'port_c_scope_25045: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_25049: {
                                    x = (*(*EIGEN.offset(kloop as isize)).offset(l as isize)
                                        - CGlobals::ChemP)
                                        * CGlobals::Beta;
                                    if x <= -x_cut {
                                        FermiF = 1.0f64;
                                    } else if x >= x_cut {
                                        FermiF = 0.0f64;
                                    } else {
                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                    }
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
            if fabs(Dnum) < 10e-14f64 {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int && loop_num < 2000 as ::core::ffi::c_int) {
            break;
        }
    }
    *Eele0.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
    *Eele0.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
    'port_c_scope_11520: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < T_knum {
            'port_c_scope_24859: {
                'port_c_scope_24860: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_24864: {
                            x = (*(*EIGEN.offset(kloop as isize)).offset(l as isize)
                                - CGlobals::ChemP)
                                * CGlobals::Beta;
                            if x <= -x_cut {
                                FermiF = 1.0f64;
                            } else if x_cut <= x {
                                FermiF = 0.0f64;
                            } else {
                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                            }
                            *Eele0.offset(0 as ::core::ffi::c_int as isize) += FermiF
                                * *(*EIGEN.offset(kloop as isize)).offset(l as isize)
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
        'port_c_scope_24812: {
            printf(
                b"ChemP=%18.15f, Eele0[0]=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ChemP,
                *Eele0.offset(0 as ::core::ffi::c_int as isize),
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut Etime);
    time11 += Etime - Stime;
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_21286: {
            dtime(&raw mut Stime);
            kloop = S_knum;
            kw = *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
            'port_c_scope_21290: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    'port_c_scope_24689: {
                        *CDM0.offset(i as isize) = 0.0f64;
                        *CDM1.offset(i as isize) = 0.0f64;
                        *CDM2.offset(i as isize) = 0.0f64;
                        *CDM3.offset(i as isize) = 0.0f64;
                        *EDM0.offset(i as isize) = 0.0f64;
                        *EDM1.offset(i as isize) = 0.0f64;
                        *EDM2.offset(i as isize) = 0.0f64;
                        *EDM3.offset(i as isize) = 0.0f64;
                        *iDM0.offset(i as isize) = 0.0f64;
                        *iDM1.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            po = 0 as ::core::ffi::c_int;
            l = 1 as ::core::ffi::c_int;
            loop {
                'port_c_scope_24529: {
                    eig = *(*EIGEN.offset(kloop as isize)).offset(l as isize);
                    x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                    if x < -x_cut {
                        FermiF = 1.0f64;
                    } else if x > x_cut {
                        FermiF = 0.0f64;
                    } else {
                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                    }
                    tmp = sqrt(fabs(FermiF * kw));
                    'port_c_scope_24544: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= 2 as ::core::ffi::c_int * n {
                            'port_c_scope_24572: {
                                (*(*H.offset(i1 as isize)).offset(l as isize)).r *= tmp;
                                (*(*H.offset(i1 as isize)).offset(l as isize)).i *= tmp;
                            }
                            i1 += 1;
                        }
                    }
                    if FermiF <= FermiEps && po == 0 as ::core::ffi::c_int {
                        'port_c_scope_24550: {
                            lmax = l;
                            po = 1 as ::core::ffi::c_int;
                        }
                    }
                    l += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && l <= MaxN) {
                    break;
                }
            }
            if po == 0 as ::core::ffi::c_int {
                lmax = MaxN;
            }
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_21296: {
                AN = 1 as ::core::ffi::c_int;
                while AN <= CGlobals::atomnum {
                    'port_c_scope_24398: {
                        GA_AN = *order_GA.offset(AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        (*(*H.offset(0 as ::core::ffi::c_int as isize)).offset(AN as isize)).r =
                            k as ::core::ffi::c_double;
                        'port_c_scope_24403: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_24407: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    k += tnoA * tnoB;
                                }
                                LB_AN += 1;
                            }
                        }
                    }
                    AN += 1;
                }
            }
            k1 = *T_KGrids1.offset(kloop as isize);
            k2 = *T_KGrids2.offset(kloop as isize);
            k3 = *T_KGrids3.offset(kloop as isize);
            crate::port_openmp::parallel(&|| {
                // Original C1588 private bindings; the join precedes the original continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut AN: ::core::ffi::c_int = 0;
                let mut GA_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tnoA: ::core::ffi::c_int = 0;
                let mut Anum: ::core::ffi::c_int = 0;
                let mut k: ::core::ffi::c_int = 0;
                let mut LB_AN: ::core::ffi::c_int = 0;
                let mut GB_AN: ::core::ffi::c_int = 0;
                let mut RnB: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tnoB: ::core::ffi::c_int = 0;
                let mut Bnum: ::core::ffi::c_int = 0;
                let mut l1: ::core::ffi::c_int = 0;
                let mut l2: ::core::ffi::c_int = 0;
                let mut l3: ::core::ffi::c_int = 0;
                let mut kRn: ::core::ffi::c_double = 0.;
                let mut qRn: ::core::ffi::c_double = 0.;
                let mut si1: ::core::ffi::c_double = 0.;
                let mut co1: ::core::ffi::c_double = 0.;
                let mut si2: ::core::ffi::c_double = 0.;
                let mut co2: ::core::ffi::c_double = 0.;
                let mut i: ::core::ffi::c_int = 0;
                let mut ia: ::core::ffi::c_int = 0;
                let mut ib: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut ja: ::core::ffi::c_int = 0;
                let mut jb: ::core::ffi::c_int = 0;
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
                let mut l: ::core::ffi::c_int = 0;
                let mut tmp: ::core::ffi::c_double = 0.;
                let mut po: ::core::ffi::c_int = 0;
                let mut ID: ::core::ffi::c_int = 0;
                'port_c_scope_21300: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_22482: {
                        AN = 1 as ::core::ffi::c_int + OMPID;
                        while AN <= CGlobals::atomnum {
                            'port_c_scope_22486: {
                                GA_AN = *order_GA.offset(AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                Anum = *MP.offset(GA_AN as isize);
                                k = (*(*H.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(AN as isize))
                                .r as ::core::ffi::c_int;
                                'port_c_scope_22492: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_22496: {
                                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            RnB = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            Bnum = *MP.offset(GB_AN as isize);
                                            l1 = *(*CGlobals::atv_ijk.offset(RnB as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            l2 = *(*CGlobals::atv_ijk.offset(RnB as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                            l3 = *(*CGlobals::atv_ijk.offset(RnB as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                            kRn = k1 * l1 as ::core::ffi::c_double
                                                + k2 * l2 as ::core::ffi::c_double
                                                + k3 * l3 as ::core::ffi::c_double;
                                            qRn = CGlobals::q1_GB * l1 as ::core::ffi::c_double
                                                + CGlobals::q2_GB * l2 as ::core::ffi::c_double
                                                + CGlobals::q3_GB * l3 as ::core::ffi::c_double;
                                            si1 = sin(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                            co1 = cos(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                            si2 = sin(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                            co2 = cos(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                            'port_c_scope_22511: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_22515: {
                                                        ia = Anum + i;
                                                        ib = Anum + i + n;
                                                        'port_c_scope_22518: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_22522: {
                                                                    ja = Bnum + j;
                                                                    jb = Bnum + j + n;
                                                                    po = 0 as ::core::ffi::c_int;
                                                                    ID = 0 as ::core::ffi::c_int;
                                                                    loop {
                                                                        'port_c_scope_23984: {
                                                                            if *MPI_CDM1_flag
                                                                                .offset(ID as isize)
                                                                                != 0
                                                                                && *SP_NZeros
                                                                                    .offset(
                                                                                        ID as isize,
                                                                                    )
                                                                                    <= k
                                                                                && k < *SP_NZeros
                                                                                    .offset(
                                                                                        ID as isize,
                                                                                    )
                                                                                    + *My_NZeros
                                                                                        .offset(
                                                                                        ID as isize,
                                                                                    )
                                                                            {
                                                                                po = 1 as ::core::ffi::c_int;
                                                                            }
                                                                            ID += 1;
                                                                        }
                                                                        if !(po == 0
                                                                            as ::core::ffi::c_int
                                                                            && ID < numprocs0)
                                                                        {
                                                                            break;
                                                                        }
                                                                    }
                                                                    if po == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_22533: {
                                                                            let mut d1: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d2: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d3: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d4: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d5: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d6: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d7: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d8: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d9: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d10: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d11: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d12: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d13: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d14: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d15: ::core::ffi::c_double = 0.0f64;
                                                                            let mut d16: ::core::ffi::c_double = 0.0f64;
                                                                            'port_c_scope_22552: {
                                                                                'port_c_scope_23204: {
                                                                                    l = 1 as ::core::ffi::c_int;
                                                                                    while l <= lmax
                                                                                    {
                                                                                        'port_c_scope_23464: {
                                                                                            let mut RedumA: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ia as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(ja as isize)).offset(l as isize)).r
                                                                                            + (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).i;
                                                                                            let mut ImdumA: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ia as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(ja as isize)).offset(l as isize)).i
                                                                                            - (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).r;
                                                                                            let mut RedumB: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ib as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(jb as isize)).offset(l as isize)).r
                                                                                            + (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).i;
                                                                                            let mut ImdumB: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ib as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(jb as isize)).offset(l as isize)).i
                                                                                            - (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).r;
                                                                                            let mut RedumC: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ia as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(jb as isize)).offset(l as isize)).r
                                                                                            + (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).i;
                                                                                            let mut ImdumC: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ia as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(jb as isize)).offset(l as isize)).i
                                                                                            - (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).r;
                                                                                            let mut RedumD: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ib as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(ja as isize)).offset(l as isize)).r
                                                                                            + (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).i;
                                                                                            let mut ImdumD: ::core::ffi::c_double = (*(*H
                                                                                            .offset(ib as isize))
                                                                                            .offset(l as isize))
                                                                                            .r * (*(*H.offset(ja as isize)).offset(l as isize)).i
                                                                                            - (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).r;
                                                                                            let mut eig: ::core::ffi::c_double = *(*EIGEN
                                                                                            .offset(kloop as isize))
                                                                                            .offset(l as isize);
                                                                                            d1 += RedumA;
                                                                                            d2 += ImdumA;
                                                                                            d3 += RedumB;
                                                                                            d4 += ImdumB;
                                                                                            d5 += RedumC;
                                                                                            d6 += ImdumC;
                                                                                            d13 += RedumD;
                                                                                            d14 += ImdumD;
                                                                                            d7 += RedumA * eig;
                                                                                            d8 += ImdumA * eig;
                                                                                            d9 += RedumB * eig;
                                                                                            d10 += ImdumB * eig;
                                                                                            d11 += RedumC * eig;
                                                                                            d12 += ImdumC * eig;
                                                                                            d15 += RedumD * eig;
                                                                                            d16 += ImdumD * eig;
                                                                                        }
                                                                                        l += 1;
                                                                                    }
                                                                                }
                                                                                *CDM0.offset(
                                                                                    k as isize,
                                                                                ) += co1 * d1
                                                                                    - si1 * d2;
                                                                                *iDM0.offset(
                                                                                    k as isize,
                                                                                ) += si1 * d1
                                                                                    + co1 * d2;
                                                                                *CDM1.offset(
                                                                                    k as isize,
                                                                                ) += co2 * d3
                                                                                    - si2 * d4;
                                                                                *iDM1.offset(
                                                                                    k as isize,
                                                                                ) += si2 * d3
                                                                                    + co2 * d4;
                                                                                *CDM2.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d5 * co1
                                                                                        + co2
                                                                                            * d13
                                                                                        - d6 * si1
                                                                                        - si2
                                                                                            * d14);
                                                                                *CDM3.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d5 * si1
                                                                                        + si2
                                                                                            * d13
                                                                                        + d6 * co1
                                                                                        + co2
                                                                                            * d14);
                                                                                *EDM0.offset(
                                                                                    k as isize,
                                                                                ) += co1 * d7
                                                                                    - si1 * d8;
                                                                                *EDM1.offset(
                                                                                    k as isize,
                                                                                ) += co2 * d9
                                                                                    - si2 * d10;
                                                                                *EDM2.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d11 * co1
                                                                                        + co2
                                                                                            * d15
                                                                                        - d12
                                                                                            * si1
                                                                                        - si2
                                                                                            * d16);
                                                                                *EDM3.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d11 * si1
                                                                                        + si2
                                                                                            * d15
                                                                                        + d12
                                                                                            * co1
                                                                                        + co2
                                                                                            * d16);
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
                            AN += Nthrds;
                        }
                    }
                }
            });
            dtime(&raw mut Etime);
            time12 += Etime - Stime;
            dtime(&raw mut Stime);
            'port_c_scope_21304: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_22166: {
                        if *MPI_CDM1_flag.offset(ID as isize) != 0 {
                            'port_c_scope_22169: {
                                k = *SP_NZeros.offset(ID as isize);
                                MPI_Reduce(
                                    CDM0.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    RH0.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *My_NZeros.offset(ID as isize),
                                    MPI_DOUBLE,
                                    MPI_SUM,
                                    0 as ::core::ffi::c_int,
                                    *MPI_CommWD_CDM1.offset(ID as isize),
                                );
                                MPI_Reduce(
                                    CDM1.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    RH1.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *My_NZeros.offset(ID as isize),
                                    MPI_DOUBLE,
                                    MPI_SUM,
                                    0 as ::core::ffi::c_int,
                                    *MPI_CommWD_CDM1.offset(ID as isize),
                                );
                                MPI_Reduce(
                                    CDM2.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    RH2.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *My_NZeros.offset(ID as isize),
                                    MPI_DOUBLE,
                                    MPI_SUM,
                                    0 as ::core::ffi::c_int,
                                    *MPI_CommWD_CDM1.offset(ID as isize),
                                );
                                MPI_Reduce(
                                    CDM3.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    RH3.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *My_NZeros.offset(ID as isize),
                                    MPI_DOUBLE,
                                    MPI_SUM,
                                    0 as ::core::ffi::c_int,
                                    *MPI_CommWD_CDM1.offset(ID as isize),
                                );
                                MPI_Reduce(
                                    iDM0.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    IH0.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *My_NZeros.offset(ID as isize),
                                    MPI_DOUBLE,
                                    MPI_SUM,
                                    0 as ::core::ffi::c_int,
                                    *MPI_CommWD_CDM1.offset(ID as isize),
                                );
                                MPI_Reduce(
                                    iDM1.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    IH1.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *My_NZeros.offset(ID as isize),
                                    MPI_DOUBLE,
                                    MPI_SUM,
                                    0 as ::core::ffi::c_int,
                                    *MPI_CommWD_CDM1.offset(ID as isize),
                                );
                            }
                        }
                    }
                    ID += 1;
                }
            }
            dtime(&raw mut Etime);
            time13 += Etime - Stime;
            dtime(&raw mut Stime);
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_21309: {
                AN = 1 as ::core::ffi::c_int;
                while AN <= CGlobals::atomnum {
                    'port_c_scope_21835: {
                        GA_AN = *order_GA.offset(AN as isize);
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_21840: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_21844: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    'port_c_scope_21848: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_21852: {
                                                'port_c_scope_21853: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_21857: {
                                                            if 1 as ::core::ffi::c_int <= MA_AN
                                                                && MA_AN <= CGlobals::Matomnum
                                                            {
                                                                'port_c_scope_21863: {
                                                                    *(*(*(*(*CDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH0.offset(k as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH1.offset(k as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH2.offset(k as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH3.offset(k as isize);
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
                                                                    .offset(j as isize) =
                                                                        *IH0.offset(k as isize);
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
                                                                    .offset(j as isize) =
                                                                        *IH1.offset(k as isize);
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
            dtime(&raw mut Etime);
            time14 += Etime - Stime;
            'port_c_scope_21314: {
                dtime(&raw mut Stime);
                'port_c_scope_21316: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs0 {
                        'port_c_scope_21608: {
                            if *MPI_CDM1_flag.offset(ID as isize) != 0 {
                                'port_c_scope_21611: {
                                    k = *SP_NZeros.offset(ID as isize);
                                    MPI_Reduce(
                                        EDM0.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        RH0.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        *My_NZeros.offset(ID as isize),
                                        MPI_DOUBLE,
                                        MPI_SUM,
                                        0 as ::core::ffi::c_int,
                                        *MPI_CommWD_CDM1.offset(ID as isize),
                                    );
                                    MPI_Reduce(
                                        EDM1.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        RH1.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        *My_NZeros.offset(ID as isize),
                                        MPI_DOUBLE,
                                        MPI_SUM,
                                        0 as ::core::ffi::c_int,
                                        *MPI_CommWD_CDM1.offset(ID as isize),
                                    );
                                    MPI_Reduce(
                                        EDM2.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        RH2.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        *My_NZeros.offset(ID as isize),
                                        MPI_DOUBLE,
                                        MPI_SUM,
                                        0 as ::core::ffi::c_int,
                                        *MPI_CommWD_CDM1.offset(ID as isize),
                                    );
                                    MPI_Reduce(
                                        EDM3.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        RH3.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        *My_NZeros.offset(ID as isize),
                                        MPI_DOUBLE,
                                        MPI_SUM,
                                        0 as ::core::ffi::c_int,
                                        *MPI_CommWD_CDM1.offset(ID as isize),
                                    );
                                }
                            }
                        }
                        ID += 1;
                    }
                }
                dtime(&raw mut Etime);
                time15 += Etime - Stime;
                dtime(&raw mut Stime);
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_21321: {
                    AN = 1 as ::core::ffi::c_int;
                    while AN <= CGlobals::atomnum {
                        'port_c_scope_21339: {
                            GA_AN = *order_GA.offset(AN as isize);
                            MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_21344: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_21348: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_21352: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_21356: {
                                                    'port_c_scope_21357: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_21361: {
                                                                if 1 as ::core::ffi::c_int <= MA_AN
                                                                    && MA_AN <= CGlobals::Matomnum
                                                                {
                                                                    'port_c_scope_21367: {
                                                                        *(*(*(*(*EDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH0.offset(k as isize);
                                                                        *(*(*(*(*EDM.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH1.offset(k as isize);
                                                                        *(*(*(*(*EDM.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH2.offset(k as isize);
                                                                        *(*(*(*(*EDM.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH3.offset(k as isize);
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
                dtime(&raw mut Etime);
                time16 += Etime - Stime;
            }
        }
    }
    dtime(&raw mut EiloopTime);
    if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_21259: {
            printf(
                b"<Band_DFT>  Eigen, time=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                EiloopTime - SiloopTime,
            );
        }
    }
    SiloopTime = EiloopTime;
    fflush(CGlobals::stdout);
    dtime(&raw mut SiloopTime);
    if all_knum != 1 as ::core::ffi::c_int {
        'port_c_scope_13956: {
            'port_c_scope_13957: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    'port_c_scope_21152: {
                        *CDM0.offset(i as isize) = 0.0f64;
                        *CDM1.offset(i as isize) = 0.0f64;
                        *CDM2.offset(i as isize) = 0.0f64;
                        *CDM3.offset(i as isize) = 0.0f64;
                        *EDM0.offset(i as isize) = 0.0f64;
                        *EDM1.offset(i as isize) = 0.0f64;
                        *EDM2.offset(i as isize) = 0.0f64;
                        *EDM3.offset(i as isize) = 0.0f64;
                        *iDM0.offset(i as isize) = 0.0f64;
                        *iDM1.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            'port_c_scope_13958: {
                kloop0 = 0 as ::core::ffi::c_int;
                while kloop0 < num_kloop0 {
                    'port_c_scope_14996: {
                        kloop = S_knum + kloop0;
                        k1 = *T_KGrids1.offset(kloop as isize);
                        k2 = *T_KGrids2.offset(kloop as isize);
                        k3 = *T_KGrids3.offset(kloop as isize);
                        'port_c_scope_15001: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_21053: {
                                    'port_c_scope_21054: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_21058: {
                                                *(*SU.offset(i as isize)).offset(j as isize) =
                                                    Complex(0.0f64, 0.0f64);
                                                *(*SL.offset(i as isize)).offset(j as isize) =
                                                    Complex(0.0f64, 0.0f64);
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_15002: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_21008: {
                                    'port_c_scope_21009: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_21013: {
                                                *(*H.offset(i as isize)).offset(j as isize) =
                                                    Complex(0.0f64, 0.0f64);
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                            && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                            && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
                            && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                            && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19696: {
                                k = 0 as ::core::ffi::c_int;
                                'port_c_scope_20369: {
                                    AN = 1 as ::core::ffi::c_int;
                                    while AN <= CGlobals::atomnum {
                                        'port_c_scope_20373: {
                                            GA_AN = *order_GA.offset(AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            Anum = *MP.offset(GA_AN as isize);
                                            'port_c_scope_20378: {
                                                LB_AN = 0 as ::core::ffi::c_int;
                                                while LB_AN
                                                    <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                {
                                                    'port_c_scope_20382: {
                                                        GB_AN = *(*CGlobals::natn
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                        Rn = *(*CGlobals::ncn
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(GB_AN as isize);
                                                        tnoB = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        Bnum = *MP.offset(GB_AN as isize);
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
                                                        qRn = CGlobals::q1_GB
                                                            * l1 as ::core::ffi::c_double
                                                            + CGlobals::q2_GB
                                                                * l2 as ::core::ffi::c_double
                                                            + CGlobals::q3_GB
                                                                * l3 as ::core::ffi::c_double;
                                                        si1 =
                                                            sin(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                        co1 =
                                                            cos(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                        si2 =
                                                            sin(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                        co2 =
                                                            cos(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                        'port_c_scope_20397: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_20401: {
                                                                    'port_c_scope_20402: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tnoB {
                                                                            'port_c_scope_20406: {
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co2
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si2
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co1
                                                                                    * *RH0.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si1
                                                                                    * *RH0.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i + n)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j + n)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co2
                                                                                    * *RH1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i + n)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j + n)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si2
                                                                                    * *RH1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j + n)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co1
                                                                                    * *RH2.offset(
                                                                                        k as isize,
                                                                                    )
                                                                                    - si1 * *RH3
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j + n)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si1
                                                                                    * *RH2.offset(
                                                                                        k as isize,
                                                                                    )
                                                                                    + co1 * *RH3
                                                                                        .offset(
                                                                                        k as isize,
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
                                                    LB_AN += 1;
                                                }
                                            }
                                        }
                                        AN += 1;
                                    }
                                }
                            }
                        } else {
                            'port_c_scope_19697: {
                                k = 0 as ::core::ffi::c_int;
                                'port_c_scope_19699: {
                                    AN = 1 as ::core::ffi::c_int;
                                    while AN <= CGlobals::atomnum {
                                        'port_c_scope_19703: {
                                            GA_AN = *order_GA.offset(AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            Anum = *MP.offset(GA_AN as isize);
                                            'port_c_scope_19708: {
                                                LB_AN = 0 as ::core::ffi::c_int;
                                                while LB_AN
                                                    <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                {
                                                    'port_c_scope_19712: {
                                                        GB_AN = *(*CGlobals::natn
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                        Rn = *(*CGlobals::ncn
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(GB_AN as isize);
                                                        tnoB = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        Bnum = *MP.offset(GB_AN as isize);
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
                                                        qRn = CGlobals::q1_GB
                                                            * l1 as ::core::ffi::c_double
                                                            + CGlobals::q2_GB
                                                                * l2 as ::core::ffi::c_double
                                                            + CGlobals::q3_GB
                                                                * l3 as ::core::ffi::c_double;
                                                        si1 =
                                                            sin(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                        co1 =
                                                            cos(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                        si2 =
                                                            sin(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                        co2 =
                                                            cos(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                        'port_c_scope_19727: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_19731: {
                                                                    'port_c_scope_19732: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tnoB {
                                                                            'port_c_scope_19736: {
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SU.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si1
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co2
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*SL.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si2
                                                                                    * *S1.offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co1
                                                                                    * *RH0.offset(
                                                                                        k as isize,
                                                                                    )
                                                                                    - si1 * *IH0
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si1
                                                                                    * *RH0.offset(
                                                                                        k as isize,
                                                                                    )
                                                                                    + co1 * *IH0
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i + n)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j + n)
                                                                                        as isize,
                                                                                ))
                                                                                .r += co2
                                                                                    * *RH1.offset(
                                                                                        k as isize,
                                                                                    )
                                                                                    - si2 * *IH1
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset(
                                                                                    (Anum + i + n)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + j + n)
                                                                                        as isize,
                                                                                ))
                                                                                .i += si2
                                                                                    * *RH1.offset(
                                                                                        k as isize,
                                                                                    )
                                                                                    + co2 * *IH1
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    );
                                                                                (*(*H.offset((Anum + i) as isize))
                                                                                    .offset((Bnum + j + n) as isize))
                                                                                    .r
                                                                                    += co1 * *RH2.offset(k as isize)
                                                                                        - si1 * (*RH3.offset(k as isize) + *IH2.offset(k as isize));
                                                                                (*(*H.offset((Anum + i) as isize))
                                                                                    .offset((Bnum + j + n) as isize))
                                                                                    .i
                                                                                    += si1 * *RH2.offset(k as isize)
                                                                                        + co1 * (*RH3.offset(k as isize) + *IH2.offset(k as isize));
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
                            }
                        }
                        'port_c_scope_15004: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_19614: {
                                    'port_c_scope_19615: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_19619: {
                                                (*(*H.offset((j + n) as isize))
                                                    .offset(i as isize))
                                                .r = (*(*H.offset(i as isize))
                                                    .offset((j + n) as isize))
                                                .r;
                                                (*(*H.offset((j + n) as isize))
                                                    .offset(i as isize))
                                                .i = -(*(*H.offset(i as isize))
                                                    .offset((j + n) as isize))
                                                .i;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        if parallel_mode == 0 as ::core::ffi::c_int {
                            'port_c_scope_19542: {
                                EigenBand_lapack(SU, koU, n, n, 1 as ::core::ffi::c_int);
                                EigenBand_lapack(SL, koL, n, n, 1 as ::core::ffi::c_int);
                            }
                        } else {
                            'port_c_scope_19543: {
                                Eigen_PHH(
                                    *MPI_CommWD1.offset(myworld1 as isize),
                                    SU,
                                    koU,
                                    n,
                                    n,
                                    1 as ::core::ffi::c_int,
                                );
                                Eigen_PHH(
                                    *MPI_CommWD1.offset(myworld1 as isize),
                                    SL,
                                    koL,
                                    n,
                                    n,
                                    1 as ::core::ffi::c_int,
                                );
                            }
                        }
                        if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                            'port_c_scope_19467: {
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
                                'port_c_scope_19469: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_19473: {
                                            printf(
                                                b"  Eigenvalues of Up-OLP  %2d  %15.12f\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i,
                                                *koU.offset(i as isize),
                                            );
                                            printf(
                                                b"  Eigenvalues of Down-OLP  %2d  %15.12f\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i,
                                                *koL.offset(i as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                        'port_c_scope_15007: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_19397: {
                                    if *koU.offset(l as isize) < 0.0f64 {
                                        *koU.offset(l as isize) = 1.0e-14f64;
                                    }
                                    *koSU.offset(l as isize) = *koU.offset(l as isize);
                                    if *koL.offset(l as isize) < 0.0f64 {
                                        *koL.offset(l as isize) = 1.0e-14f64;
                                    }
                                    *koSL.offset(l as isize) = *koL.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                        'port_c_scope_15008: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_19349: {
                                    *koU.offset(l as isize) =
                                        1.0f64 / sqrt(*koU.offset(l as isize));
                                    *koL.offset(l as isize) =
                                        1.0f64 / sqrt(*koL.offset(l as isize));
                                }
                                l += 1;
                            }
                        }
                        'port_c_scope_15009: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_19204: {
                                    'port_c_scope_19205: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_19209: {
                                                (*(*SU.offset(i1 as isize)).offset(j1 as isize))
                                                    .r = (*(*SU.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r * *koU.offset(j1 as isize);
                                                (*(*SU.offset(i1 as isize)).offset(j1 as isize))
                                                    .i = (*(*SU.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i * *koU.offset(j1 as isize);
                                                (*(*SL.offset(i1 as isize)).offset(j1 as isize))
                                                    .r = (*(*SL.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r * *koL.offset(j1 as isize);
                                                (*(*SL.offset(i1 as isize)).offset(j1 as isize))
                                                    .i = (*(*SL.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i * *koL.offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_15010: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_19072: {
                                    'port_c_scope_19073: {
                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_19077: {
                                                Ctmp1 =
                                                    *(*SU.offset(i1 as isize)).offset(j1 as isize);
                                                Ctmp2 =
                                                    *(*SU.offset(j1 as isize)).offset(i1 as isize);
                                                *(*SU.offset(i1 as isize)).offset(j1 as isize) =
                                                    Ctmp2;
                                                *(*SU.offset(j1 as isize)).offset(i1 as isize) =
                                                    Ctmp1;
                                                Ctmp1 =
                                                    *(*SL.offset(i1 as isize)).offset(j1 as isize);
                                                Ctmp2 =
                                                    *(*SL.offset(j1 as isize)).offset(i1 as isize);
                                                *(*SL.offset(i1 as isize)).offset(j1 as isize) =
                                                    Ctmp2;
                                                *(*SL.offset(j1 as isize)).offset(i1 as isize) =
                                                    Ctmp1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        crate::port_openmp::parallel(&|| {
                            // Original C2128 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r0: ::core::ffi::c_double = 0.;
                            let mut sum_i0: ::core::ffi::c_double = 0.;
                            let mut sum_r1: ::core::ffi::c_double = 0.;
                            let mut sum_i1: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            'port_c_scope_15011: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_18712: {
                                    i1 = 1 as ::core::ffi::c_int + OMPID;
                                    while i1 <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_18716: {
                                            'port_c_scope_18717: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= n {
                                                    'port_c_scope_18721: {
                                                        sum_r0 = 0.0f64;
                                                        sum_i0 = 0.0f64;
                                                        sum_r1 = 0.0f64;
                                                        sum_i1 = 0.0f64;
                                                        'port_c_scope_18726: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_18798: {
                                                                    sum_r0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i0 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*SU
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .r * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r - (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .i * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i1 += (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .r * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i + (*(*H
                                                                        .offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                    .i * (*(*SL
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum_r0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sum_i0;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .r = sum_r1;
                                                        (*(*C.offset(
                                                            (2 as ::core::ffi::c_int * j1) as isize,
                                                        ))
                                                        .offset(i1 as isize))
                                                        .i = sum_i1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += Nthrds;
                                    }
                                }
                            }
                        });
                        crate::port_openmp::parallel(&|| {
                            // Original C2166 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r0: ::core::ffi::c_double = 0.;
                            let mut sum_i0: ::core::ffi::c_double = 0.;
                            let mut sum_r1: ::core::ffi::c_double = 0.;
                            let mut sum_i1: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            'port_c_scope_15012: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_18352: {
                                    i1 = 1 as ::core::ffi::c_int + OMPID;
                                    while i1 <= n {
                                        'port_c_scope_18356: {
                                            'port_c_scope_18357: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 2 as ::core::ffi::c_int * n {
                                                    'port_c_scope_18361: {
                                                        sum_r0 = 0.0f64;
                                                        sum_i0 = 0.0f64;
                                                        sum_r1 = 0.0f64;
                                                        sum_i1 = 0.0f64;
                                                        'port_c_scope_18366: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_18438: {
                                                                    sum_r0 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r + (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i;
                                                                    sum_i0 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .i - (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .r;
                                                                    sum_r1 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r + (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i;
                                                                    sum_i1 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .i - (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset((l + n) as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .r = sum_r0;
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .i = sum_i0;
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .r = sum_r1;
                                                        (*(*H.offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .offset(j1 as isize))
                                                        .i = sum_i1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += Nthrds;
                                    }
                                }
                            }
                        });
                        'port_c_scope_15013: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_18277: {
                                    'port_c_scope_18278: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_18282: {
                                                (*(*C.offset(i1 as isize)).offset(j1 as isize)).r =
                                                    (*(*H.offset(i1 as isize)).offset(j1 as isize))
                                                        .r;
                                                (*(*C.offset(i1 as isize)).offset(j1 as isize)).i =
                                                    (*(*H.offset(i1 as isize)).offset(j1 as isize))
                                                        .i;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        EV_cut0 = Threshold_OLP_Eigen;
                        'port_c_scope_15015: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_18003: {
                                    if *koSU.offset(i1 as isize) < EV_cut0 {
                                        'port_c_scope_18216: {
                                            (*(*C.offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .r += pow(*koSU.offset(i1 as isize) / EV_cut0, -2.0f64)
                                                - 1.0f64;
                                        }
                                    }
                                    if *koSL.offset(i1 as isize) < EV_cut0 {
                                        'port_c_scope_18171: {
                                            (*(*C.offset(
                                                (2 as ::core::ffi::c_int * i1) as isize,
                                            ))
                                            .offset((2 as ::core::ffi::c_int * i1) as isize))
                                            .r += pow(*koSL.offset(i1 as isize) / EV_cut0, -2.0f64)
                                                - 1.0f64;
                                        }
                                    }
                                    if 1.0e+3f64
                                        < (*(*C.offset(
                                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .offset(
                                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                    {
                                        'port_c_scope_18008: {
                                            'port_c_scope_18009: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= 2 as ::core::ffi::c_int * n {
                                                    'port_c_scope_18063: {
                                                        *(*C.offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(j1 as isize) =
                                                            Complex(0.0f64, 0.0f64);
                                                        *(*C.offset(j1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1
                                                                - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) = Complex(0.0f64, 0.0f64);
                                                        *(*C.offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ))
                                                        .offset(j1 as isize) =
                                                            Complex(0.0f64, 0.0f64);
                                                        *(*C.offset(j1 as isize)).offset(
                                                            (2 as ::core::ffi::c_int * i1) as isize,
                                                        ) = Complex(0.0f64, 0.0f64);
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                            *(*C.offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .offset(
                                                (2 as ::core::ffi::c_int * i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ) = Complex(1.0e+4f64, 0.0f64);
                                            *(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                                                .offset((2 as ::core::ffi::c_int * i1) as isize) =
                                                Complex(1.0e+4f64, 0.0f64);
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        dtime(&raw mut Stime);
                        n1 = 2 as ::core::ffi::c_int * n;
                        if parallel_mode == 0 as ::core::ffi::c_int {
                            'port_c_scope_17929: {
                                EigenBand_lapack(
                                    C,
                                    ko,
                                    2 as ::core::ffi::c_int * n,
                                    MaxN,
                                    1 as ::core::ffi::c_int,
                                );
                            }
                        } else {
                            'port_c_scope_17930: {
                                Eigen_PHH(
                                    *MPI_CommWD1.offset(myworld1 as isize),
                                    C,
                                    ko,
                                    2 as ::core::ffi::c_int * n,
                                    MaxN,
                                    1 as ::core::ffi::c_int,
                                );
                            }
                        }
                        dtime(&raw mut Etime);
                        time5 += Etime - Stime;
                        'port_c_scope_15021: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= MaxN {
                                *(*EIGEN.offset(kloop as isize)).offset(l as isize) =
                                    *ko.offset(l as isize);
                                l += 1;
                            }
                        }
                        if 3 as ::core::ffi::c_int <= CGlobals::level_stdout
                            && 0 as ::core::ffi::c_int <= kloop
                        {
                            'port_c_scope_17820: {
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
                                'port_c_scope_17822: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_17826: {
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
                        'port_c_scope_15023: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_17690: {
                                    'port_c_scope_17691: {
                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_17695: {
                                                Ctmp1 =
                                                    *(*SU.offset(i1 as isize)).offset(j1 as isize);
                                                Ctmp2 =
                                                    *(*SU.offset(j1 as isize)).offset(i1 as isize);
                                                *(*SU.offset(i1 as isize)).offset(j1 as isize) =
                                                    Ctmp2;
                                                *(*SU.offset(j1 as isize)).offset(i1 as isize) =
                                                    Ctmp1;
                                                Ctmp1 =
                                                    *(*SL.offset(i1 as isize)).offset(j1 as isize);
                                                Ctmp2 =
                                                    *(*SL.offset(j1 as isize)).offset(i1 as isize);
                                                *(*SL.offset(i1 as isize)).offset(j1 as isize) =
                                                    Ctmp2;
                                                *(*SL.offset(j1 as isize)).offset(i1 as isize) =
                                                    Ctmp1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        dtime(&raw mut Stime);
                        'port_c_scope_15025: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_17599: {
                                    'port_c_scope_17600: {
                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                        while j1 <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_17604: {
                                                Ctmp1 =
                                                    *(*C.offset(i1 as isize)).offset(j1 as isize);
                                                Ctmp2 =
                                                    *(*C.offset(j1 as isize)).offset(i1 as isize);
                                                *(*C.offset(i1 as isize)).offset(j1 as isize) =
                                                    Ctmp2;
                                                *(*C.offset(j1 as isize)).offset(i1 as isize) =
                                                    Ctmp1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        crate::port_openmp::parallel(&|| {
                            // Original C2299 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut i1: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            let mut sum_r0: ::core::ffi::c_double = 0.;
                            let mut sum_i0: ::core::ffi::c_double = 0.;
                            let mut sum_r1: ::core::ffi::c_double = 0.;
                            let mut sum_i1: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            let mut l1: ::core::ffi::c_int = 0;
                            'port_c_scope_15026: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_17243: {
                                    i1 = 1 as ::core::ffi::c_int + OMPID;
                                    while i1 <= n {
                                        'port_c_scope_17247: {
                                            'port_c_scope_17248: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= n1 {
                                                    'port_c_scope_17252: {
                                                        sum_r0 = 0.0f64;
                                                        sum_i0 = 0.0f64;
                                                        sum_r1 = 0.0f64;
                                                        sum_i1 = 0.0f64;
                                                        l1 = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_17258: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= n {
                                                                'port_c_scope_17329: {
                                                                    l1 += 1;
                                                                    sum_r0 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r - (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i;
                                                                    sum_i0 += (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i + (*(*SU
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r;
                                                                    l1 += 1;
                                                                    sum_r1 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r - (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i;
                                                                    sum_i1 += (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .r * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .i + (*(*SL
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                    .i * (*(*C
                                                                        .offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                    .r;
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        (*(*H.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .r = sum_r0;
                                                        (*(*H.offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                        .i = sum_i0;
                                                        (*(*H.offset((i1 + n) as isize))
                                                            .offset(j1 as isize))
                                                        .r = sum_r1;
                                                        (*(*H.offset((i1 + n) as isize))
                                                            .offset(j1 as isize))
                                                        .i = sum_i1;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += Nthrds;
                                    }
                                }
                            }
                        });
                        dtime(&raw mut Etime);
                        time6 += Etime - Stime;
                        kw = *T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                        po = 0 as ::core::ffi::c_int;
                        l = 1 as ::core::ffi::c_int;
                        loop {
                            'port_c_scope_17054: {
                                eig = *(*EIGEN.offset(kloop as isize)).offset(l as isize);
                                x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                                if x < -x_cut {
                                    FermiF = 1.0f64;
                                } else if x > x_cut {
                                    FermiF = 0.0f64;
                                } else {
                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                }
                                tmp = sqrt(fabs(FermiF * kw));
                                'port_c_scope_17069: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_17100: {
                                            (*(*H.offset(i1 as isize)).offset(l as isize)).r *= tmp;
                                            (*(*H.offset(i1 as isize)).offset(l as isize)).i *= tmp;
                                        }
                                        i1 += 1;
                                    }
                                }
                                if FermiF <= FermiEps && po == 0 as ::core::ffi::c_int {
                                    'port_c_scope_17075: {
                                        lmax = l;
                                        po = 1 as ::core::ffi::c_int;
                                    }
                                }
                                l += 1;
                            }
                            if !(po == 0 as ::core::ffi::c_int && l <= MaxN) {
                                break;
                            }
                        }
                        if po == 0 as ::core::ffi::c_int {
                            lmax = MaxN;
                        }
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_15035: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_16921: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    (*(*H.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(AN as isize))
                                    .r = k as ::core::ffi::c_double;
                                    'port_c_scope_16926: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_16930: {
                                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                k += tnoA * tnoB;
                                            }
                                            LB_AN += 1;
                                        }
                                    }
                                }
                                AN += 1;
                            }
                        }
                        dtime(&raw mut Stime);
                        crate::port_openmp::parallel(&|| {
                            // Original C2409 private bindings; the join precedes the original continuation.
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut AN: ::core::ffi::c_int = 0;
                            let mut GA_AN: ::core::ffi::c_int = 0;
                            let mut wanA: ::core::ffi::c_int = 0;
                            let mut tnoA: ::core::ffi::c_int = 0;
                            let mut Anum: ::core::ffi::c_int = 0;
                            let mut k: ::core::ffi::c_int = 0;
                            let mut LB_AN: ::core::ffi::c_int = 0;
                            let mut GB_AN: ::core::ffi::c_int = 0;
                            let mut RnB: ::core::ffi::c_int = 0;
                            let mut wanB: ::core::ffi::c_int = 0;
                            let mut tnoB: ::core::ffi::c_int = 0;
                            let mut Bnum: ::core::ffi::c_int = 0;
                            let mut l1: ::core::ffi::c_int = 0;
                            let mut l2: ::core::ffi::c_int = 0;
                            let mut l3: ::core::ffi::c_int = 0;
                            let mut kRn: ::core::ffi::c_double = 0.;
                            let mut qRn: ::core::ffi::c_double = 0.;
                            let mut si1: ::core::ffi::c_double = 0.;
                            let mut co1: ::core::ffi::c_double = 0.;
                            let mut si2: ::core::ffi::c_double = 0.;
                            let mut co2: ::core::ffi::c_double = 0.;
                            let mut i: ::core::ffi::c_int = 0;
                            let mut ia: ::core::ffi::c_int = 0;
                            let mut ib: ::core::ffi::c_int = 0;
                            let mut j: ::core::ffi::c_int = 0;
                            let mut ja: ::core::ffi::c_int = 0;
                            let mut jb: ::core::ffi::c_int = 0;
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
                            let mut d11: ::core::ffi::c_double = 0.;
                            let mut d12: ::core::ffi::c_double = 0.;
                            let mut d13: ::core::ffi::c_double = 0.;
                            let mut d14: ::core::ffi::c_double = 0.;
                            let mut d15: ::core::ffi::c_double = 0.;
                            let mut d16: ::core::ffi::c_double = 0.;
                            let mut l: ::core::ffi::c_int = 0;
                            let mut RedumA: ::core::ffi::c_double = 0.;
                            let mut ImdumA: ::core::ffi::c_double = 0.;
                            let mut Redum2A: ::core::ffi::c_double = 0.;
                            let mut RedumB: ::core::ffi::c_double = 0.;
                            let mut ImdumB: ::core::ffi::c_double = 0.;
                            let mut Redum2B: ::core::ffi::c_double = 0.;
                            let mut RedumC: ::core::ffi::c_double = 0.;
                            let mut ImdumC: ::core::ffi::c_double = 0.;
                            let mut Redum2C: ::core::ffi::c_double = 0.;
                            let mut RedumD: ::core::ffi::c_double = 0.;
                            let mut ImdumD: ::core::ffi::c_double = 0.;
                            let mut Imdum2D: ::core::ffi::c_double = 0.;
                            let mut eig: ::core::ffi::c_double = 0.;
                            'port_c_scope_15037: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_15057: {
                                    AN = 1 as ::core::ffi::c_int + OMPID;
                                    while AN <= CGlobals::atomnum {
                                        'port_c_scope_15061: {
                                            GA_AN = *order_GA.offset(AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            Anum = *MP.offset(GA_AN as isize);
                                            k = (*(*H.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(AN as isize))
                                            .r
                                                as ::core::ffi::c_int;
                                            'port_c_scope_15067: {
                                                LB_AN = 0 as ::core::ffi::c_int;
                                                while LB_AN
                                                    <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                {
                                                    'port_c_scope_15071: {
                                                        GB_AN = *(*CGlobals::natn
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                        RnB = *(*CGlobals::ncn
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(GB_AN as isize);
                                                        tnoB = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        Bnum = *MP.offset(GB_AN as isize);
                                                        l1 = *(*CGlobals::atv_ijk
                                                            .offset(RnB as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                        l2 = *(*CGlobals::atv_ijk
                                                            .offset(RnB as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                        l3 = *(*CGlobals::atv_ijk
                                                            .offset(RnB as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                        kRn = k1 * l1 as ::core::ffi::c_double
                                                            + k2 * l2 as ::core::ffi::c_double
                                                            + k3 * l3 as ::core::ffi::c_double;
                                                        qRn = CGlobals::q1_GB
                                                            * l1 as ::core::ffi::c_double
                                                            + CGlobals::q2_GB
                                                                * l2 as ::core::ffi::c_double
                                                            + CGlobals::q3_GB
                                                                * l3 as ::core::ffi::c_double;
                                                        si1 =
                                                            sin(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                        co1 =
                                                            cos(2.0f64 * PI * (kRn - 0.5f64 * qRn));
                                                        si2 =
                                                            sin(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                        co2 =
                                                            cos(2.0f64 * PI * (kRn + 0.5f64 * qRn));
                                                        'port_c_scope_15086: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_15090: {
                                                                    ia = Anum + i;
                                                                    ib = Anum + i + n;
                                                                    'port_c_scope_15093: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tnoB {
                                                                            'port_c_scope_15097: {
                                                                                ja = Bnum + j;
                                                                                jb = Bnum + j + n;
                                                                                d1 = 0.0f64;
                                                                                d2 = 0.0f64;
                                                                                d3 = 0.0f64;
                                                                                d4 = 0.0f64;
                                                                                d5 = 0.0f64;
                                                                                d6 = 0.0f64;
                                                                                d13 = 0.0f64;
                                                                                d14 = 0.0f64;
                                                                                d7 = 0.0f64;
                                                                                d8 = 0.0f64;
                                                                                d9 = 0.0f64;
                                                                                d10 = 0.0f64;
                                                                                d11 = 0.0f64;
                                                                                d12 = 0.0f64;
                                                                                d15 = 0.0f64;
                                                                                d16 = 0.0f64;
                                                                                'port_c_scope_15121: {
                                                                                    'port_c_scope_15739: {
                                                                                        l = 1 as ::core::ffi::c_int;
                                                                                        while l
                                                                                            <= lmax
                                                                                        {
                                                                                            'port_c_scope_15991: {
                                                                                                RedumA = (*(*H.offset(ia as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).r
                                                                                                + (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(ja as isize)).offset(l as isize)).i;
                                                                                                ImdumA = (*(*H.offset(ia as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).i
                                                                                                - (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(ja as isize)).offset(l as isize)).r;
                                                                                                RedumB = (*(*H.offset(ib as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).r
                                                                                                + (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(jb as isize)).offset(l as isize)).i;
                                                                                                ImdumB = (*(*H.offset(ib as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).i
                                                                                                - (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(jb as isize)).offset(l as isize)).r;
                                                                                                RedumC = (*(*H.offset(ia as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).r
                                                                                                + (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(jb as isize)).offset(l as isize)).i;
                                                                                                ImdumC = (*(*H.offset(ia as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(jb as isize)).offset(l as isize)).i
                                                                                                - (*(*H.offset(ia as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(jb as isize)).offset(l as isize)).r;
                                                                                                RedumD = (*(*H.offset(ib as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).r
                                                                                                + (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(ja as isize)).offset(l as isize)).i;
                                                                                                ImdumD = (*(*H.offset(ib as isize)).offset(l as isize)).r
                                                                                                * (*(*H.offset(ja as isize)).offset(l as isize)).i
                                                                                                - (*(*H.offset(ib as isize)).offset(l as isize)).i
                                                                                                    * (*(*H.offset(ja as isize)).offset(l as isize)).r;
                                                                                                eig = *(*EIGEN.offset(kloop as isize)).offset(l as isize);
                                                                                                d1 += RedumA;
                                                                                                d2 += ImdumA;
                                                                                                d3 += RedumB;
                                                                                                d4 += ImdumB;
                                                                                                d5 += RedumC;
                                                                                                d6 += ImdumC;
                                                                                                d13 += RedumD;
                                                                                                d14 += ImdumD;
                                                                                                d7 += RedumA * eig;
                                                                                                d8 += ImdumA * eig;
                                                                                                d9 += RedumB * eig;
                                                                                                d10 += ImdumB * eig;
                                                                                                d11 += RedumC * eig;
                                                                                                d12 += ImdumC * eig;
                                                                                                d15 += RedumD * eig;
                                                                                                d16 += ImdumD * eig;
                                                                                            }
                                                                                            l += 1;
                                                                                        }
                                                                                    }
                                                                                    *CDM0
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    ) += co1 * d1
                                                                                        - si1 * d2;
                                                                                    *iDM0
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    ) += si1 * d1
                                                                                        + co1 * d2;
                                                                                    *CDM1
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    ) += co2 * d3
                                                                                        - si2 * d4;
                                                                                    *iDM1
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    ) += si2 * d3
                                                                                        + co2 * d4;
                                                                                    *CDM2.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d5 * co1
                                                                                        + co2
                                                                                            * d13
                                                                                        - d6 * si1
                                                                                        - si2
                                                                                            * d14);
                                                                                    *CDM3.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d5 * si1
                                                                                        + si2
                                                                                            * d13
                                                                                        + d6 * co1
                                                                                        + co2
                                                                                            * d14);
                                                                                    *EDM0
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    ) += co1 * d7
                                                                                        - si1 * d8;
                                                                                    *EDM1
                                                                                        .offset(
                                                                                        k as isize,
                                                                                    ) += co2 * d9
                                                                                        - si2 * d10;
                                                                                    *EDM2.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d11 * co1
                                                                                        + co2
                                                                                            * d15
                                                                                        - d12
                                                                                            * si1
                                                                                        - si2
                                                                                            * d16);
                                                                                    *EDM3.offset(
                                                                                    k as isize,
                                                                                ) += 0.5f64
                                                                                    * (d11 * si1
                                                                                        + si2
                                                                                            * d15
                                                                                        + d12
                                                                                            * co1
                                                                                        + co2
                                                                                            * d16);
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
                                        AN += Nthrds;
                                    }
                                }
                            }
                        });
                        dtime(&raw mut Etime);
                        time17 += Etime - Stime;
                    }
                    kloop0 += 1;
                }
            }
            if parallel_mode != 0 {
                'port_c_scope_14877: {
                    tmp = 1.0f64 / numprocs1 as ::core::ffi::c_double;
                    'port_c_scope_14879: {
                        i = 0 as ::core::ffi::c_int;
                        while i < size_H1 {
                            'port_c_scope_14883: {
                                *CDM0.offset(i as isize) *= tmp;
                                *CDM1.offset(i as isize) *= tmp;
                                *CDM2.offset(i as isize) *= tmp;
                                *CDM3.offset(i as isize) *= tmp;
                                *EDM0.offset(i as isize) *= tmp;
                                *EDM1.offset(i as isize) *= tmp;
                                *EDM2.offset(i as isize) *= tmp;
                                *EDM3.offset(i as isize) *= tmp;
                                *iDM0.offset(i as isize) *= tmp;
                                *iDM1.offset(i as isize) *= tmp;
                            }
                            i += 1;
                        }
                    }
                }
            }
            MPI_Allreduce(
                CDM0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *const ::core::ffi::c_void,
                RH0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                size_H1,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                CDM1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *const ::core::ffi::c_void,
                RH1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                size_H1,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                CDM2.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *const ::core::ffi::c_void,
                RH2.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                size_H1,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                CDM3.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *const ::core::ffi::c_void,
                RH3.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                size_H1,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                iDM0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *const ::core::ffi::c_void,
                IH0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                size_H1,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                iDM1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *const ::core::ffi::c_void,
                IH1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                size_H1,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_13967: {
                AN = 1 as ::core::ffi::c_int;
                while AN <= CGlobals::atomnum {
                    'port_c_scope_14367: {
                        GA_AN = *order_GA.offset(AN as isize);
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_14372: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_14376: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    'port_c_scope_14380: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_14384: {
                                                'port_c_scope_14385: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_14389: {
                                                            if 1 as ::core::ffi::c_int <= MA_AN
                                                                && MA_AN <= CGlobals::Matomnum
                                                            {
                                                                'port_c_scope_14395: {
                                                                    *(*(*(*(*CDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH0.offset(k as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH1.offset(k as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH2.offset(k as isize);
                                                                    *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *RH3.offset(k as isize);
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
                                                                    .offset(j as isize) =
                                                                        *IH0.offset(k as isize);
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
                                                                    .offset(j as isize) =
                                                                        *IH1.offset(k as isize);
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
            'port_c_scope_13970: {
                MPI_Allreduce(
                    EDM0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    RH0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    size_H1,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    EDM1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    RH1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    size_H1,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    EDM2.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    RH2.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    size_H1,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    EDM3.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    RH3.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    size_H1,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_13976: {
                    AN = 1 as ::core::ffi::c_int;
                    while AN <= CGlobals::atomnum {
                        'port_c_scope_13980: {
                            GA_AN = *order_GA.offset(AN as isize);
                            MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_13985: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_13989: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_13993: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_13997: {
                                                    'port_c_scope_13998: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_14002: {
                                                                if 1 as ::core::ffi::c_int <= MA_AN
                                                                    && MA_AN <= CGlobals::Matomnum
                                                                {
                                                                    'port_c_scope_14008: {
                                                                        *(*(*(*(*EDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH0.offset(k as isize);
                                                                        *(*(*(*(*EDM.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH1.offset(k as isize);
                                                                        *(*(*(*(*EDM.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH2.offset(k as isize);
                                                                        *(*(*(*(*EDM.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *RH3.offset(k as isize);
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
            }
        }
    }
    dtime(&raw mut EiloopTime);
    if myid0 == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_13930: {
            printf(
                b"<Band_DFT>  DM, time=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                EiloopTime - SiloopTime,
            );
        }
    }
    SiloopTime = EiloopTime;
    fflush(CGlobals::stdout);
    dum = 1.0f64 / sum_weights;
    'port_c_scope_11538: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_13533: {
                'port_c_scope_13534: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_13538: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_13543: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_13547: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        Bnum = *MP.offset(GB_AN as isize);
                                        'port_c_scope_13552: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_13695: {
                                                    'port_c_scope_13696: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_13700: {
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
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        if spin == 0 as ::core::ffi::c_int {
                                            'port_c_scope_13555: {
                                                'port_c_scope_13556: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_13560: {
                                                            'port_c_scope_13561: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_13565: {
                                                                        *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*(*(*(*CGlobals::iDM
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) * dum;
                                                                        *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*(*(*(*CGlobals::iDM
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) * dum;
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
            }
            spin += 1;
        }
    }
    My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_11540: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_12853: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_12857: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_12861: {
                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize)).offset(j as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
                                && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                                && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_12867: {
                                    'port_c_scope_13207: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < tnoA {
                                            'port_c_scope_13211: {
                                                'port_c_scope_13212: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < tnoB {
                                                        'port_c_scope_13216: {
                                                            My_Eele1[0 as ::core::ffi::c_int
                                                                as usize] = My_Eele1
                                                                [0 as ::core::ffi::c_int as usize]
                                                                + *(*(*(*(*CDM.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    * *(*(*(*(*nh.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                + *(*(*(*(*CDM.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    * *(*(*(*(*nh.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                + 2.0f64
                                                                    * *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                    * *(*(*(*(*nh.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                - 2.0f64
                                                                    * *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                    * *(*(*(*(*nh.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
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
                                'port_c_scope_12868: {
                                    'port_c_scope_12869: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < tnoA {
                                            'port_c_scope_12873: {
                                                'port_c_scope_12874: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < tnoB {
                                                        'port_c_scope_12878: {
                                                            My_Eele1[0 as ::core::ffi::c_int
                                                                as usize] = My_Eele1
                                                                [0 as ::core::ffi::c_int as usize]
                                                                + *(*(*(*(*CDM.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    * *(*(*(*(*nh.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                - *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    * *(*(*(*(*ImNL.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                + *(*(*(*(*CDM.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    * *(*(*(*(*nh.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                - *(*(*(*(*(*CGlobals::iDM
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MA_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    * *(*(*(*(*ImNL.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                + 2.0f64
                                                                    * *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                    * *(*(*(*(*nh.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                - 2.0f64
                                                                    * *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                    * (*(*(*(*(*nh.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                        + *(*(*(*(*ImNL
                                                                            .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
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
        (&raw mut My_Eele1 as *mut ::core::ffi::c_double).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
        Eele1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    *Eele1.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
    if myid0 == Host_ID {
        'port_c_scope_12519: {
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
            if fp_EV != NULL.cast() {
                'port_c_scope_12524: {
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_EV,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"Generalized Bloch Theorem is applied with q1 = %lf, q2 = %lf, q3 = %lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::q1_GB,
                        CGlobals::q2_GB,
                        CGlobals::q3_GB,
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
                        b"   Eigenvalues\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_12550: {
                        kloop = 0 as ::core::ffi::c_int;
                        while kloop < T_knum {
                            'port_c_scope_12560: {
                                if (0 as ::core::ffi::c_int) < *T_k_op.offset(kloop as isize) {
                                    'port_c_scope_12563: {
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
                                            *T_KGrids1.offset(kloop as isize),
                                            *T_KGrids2.offset(kloop as isize),
                                            *T_KGrids3.offset(kloop as isize),
                                        );
                                        'port_c_scope_12567: {
                                            l = 1 as ::core::ffi::c_int;
                                            while l <= MaxN {
                                                'port_c_scope_12571: {
                                                    fprintf(
                                                        fp_EV,
                                                        b"%5d  %18.14f\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        l,
                                                        *(*EIGEN.offset(kloop as isize))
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
                'port_c_scope_12525: {
                    printf(
                        b"Failure of saving the EV file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV);
                }
            }
        }
    }
    free(VecFkw as *mut ::core::ffi::c_void);
    free(VecFkwE as *mut ::core::ffi::c_void);
    'port_c_scope_11547: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_12484: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_11549: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_12453: {
                free(*C.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    free(KGrids1 as *mut ::core::ffi::c_void);
    free(KGrids2 as *mut ::core::ffi::c_void);
    free(KGrids3 as *mut ::core::ffi::c_void);
    'port_c_scope_11554: {
        i = 0 as ::core::ffi::c_int;
        while i < knum_i {
            'port_c_scope_12373: {
                'port_c_scope_12374: {
                    j = 0 as ::core::ffi::c_int;
                    while j < knum_j {
                        'port_c_scope_12390: {
                            free(*(*k_op.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*k_op.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(k_op as *mut ::core::ffi::c_void);
    free(T_KGrids1 as *mut ::core::ffi::c_void);
    free(T_KGrids2 as *mut ::core::ffi::c_void);
    free(T_KGrids3 as *mut ::core::ffi::c_void);
    free(T_k_op as *mut ::core::ffi::c_void);
    free(T_k_ID as *mut ::core::ffi::c_void);
    'port_c_scope_11561: {
        j = 0 as ::core::ffi::c_int;
        while j < T_knum {
            'port_c_scope_12307: {
                free(*EIGEN.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(EIGEN as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    free(order_GA as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    free(koU as *mut ::core::ffi::c_void);
    free(koL as *mut ::core::ffi::c_void);
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_12205: {
            'port_c_scope_12206: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_12210: {
                        if *MPI_CDM1_flag.offset(ID as isize) != 0 {
                            'port_c_scope_12213: {
                                MPI_Comm_free(MPI_CommWD_CDM1.offset(ID as isize) as *mut MPI_Comm);
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    free(MPI_CommWD_CDM1 as *mut ::core::ffi::c_void);
    free(MPI_CDM1_flag as *mut ::core::ffi::c_void);
    free(S1 as *mut ::core::ffi::c_void);
    free(RH0 as *mut ::core::ffi::c_void);
    free(RH1 as *mut ::core::ffi::c_void);
    free(RH2 as *mut ::core::ffi::c_void);
    free(RH3 as *mut ::core::ffi::c_void);
    free(IH0 as *mut ::core::ffi::c_void);
    free(IH1 as *mut ::core::ffi::c_void);
    free(IH2 as *mut ::core::ffi::c_void);
    free(CDM0 as *mut ::core::ffi::c_void);
    free(CDM1 as *mut ::core::ffi::c_void);
    free(CDM2 as *mut ::core::ffi::c_void);
    free(CDM3 as *mut ::core::ffi::c_void);
    free(EDM0 as *mut ::core::ffi::c_void);
    free(EDM1 as *mut ::core::ffi::c_void);
    free(EDM2 as *mut ::core::ffi::c_void);
    free(EDM3 as *mut ::core::ffi::c_void);
    free(iDM0 as *mut ::core::ffi::c_void);
    free(iDM1 as *mut ::core::ffi::c_void);
    if T_knum <= numprocs0 {
        'port_c_scope_11997: {
            if Num_Comm_World1 <= numprocs0 {
                'port_c_scope_12040: {
                    MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
                }
            }
            free(NPROCS_ID1 as *mut ::core::ffi::c_void);
            free(Comm_World1 as *mut ::core::ffi::c_void);
            free(NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(MPI_CommWD1 as *mut ::core::ffi::c_void);
        }
    }
    if all_knum == 1 as ::core::ffi::c_int {
        'port_c_scope_11918: {
            free(stat_send as *mut ::core::ffi::c_void);
            free(request_send as *mut ::core::ffi::c_void);
            free(request_recv as *mut ::core::ffi::c_void);
            free(is1 as *mut ::core::ffi::c_void);
            free(ie1 as *mut ::core::ffi::c_void);
            free(is12 as *mut ::core::ffi::c_void);
            free(ie12 as *mut ::core::ffi::c_void);
            free(is2 as *mut ::core::ffi::c_void);
            free(ie2 as *mut ::core::ffi::c_void);
        }
    }

    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_11621: {
            printf(
                b"myid0=%2d  time1 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time1,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time2 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time2,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time3 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time3,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time4 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time4,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time5 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time5,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time6 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time6,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time7 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time7,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time8 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time8,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time9 =%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time9,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time10=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time10,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time11=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time11,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time12=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time12,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time13=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time13,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time14=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time14,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time15=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time15,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time16=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time16,
            );
            fflush(CGlobals::stdout);
            printf(
                b"myid0=%2d  time17=%10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid0,
                time17,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut Uele: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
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
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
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
        pub(super) static mut Vol2: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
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
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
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
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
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
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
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
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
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
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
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
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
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
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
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
pub struct ompi_group_t {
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

pub const YOUSO10: ::core::ffi::c_int = 500;

pub const fp_bsize: ::core::ffi::c_int = 2097152;
