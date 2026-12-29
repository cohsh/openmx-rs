// Original source: source/DIIS_Mixing_Rhok.c.
// /**********************************************************************
//   DIIS_Mixing_Rhok.c:
//
//      DIIS_Mixing_Rhok.c is a subroutine to achieve self-consistent field
//      using the direct inversion in the iterative subspace in k-space.
//
//   Log of DIIS_Mixing_Rhok.c:
//
//      3/Jan/2005  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn Density_Grid_Copy_B2D(Density_Grid_B0: *mut *mut ::core::ffi::c_double);
    fn Kerker_Mixing_Rhok(
        Change_switch: ::core::ffi::c_int,
        Mix_wgt: ::core::ffi::c_double,
        ReRhok: *mut *mut *mut ::core::ffi::c_double,
        ImRhok: *mut *mut *mut ::core::ffi::c_double,
        Residual_ReRhok: *mut *mut ::core::ffi::c_double,
        Residual_ImRhok: *mut *mut ::core::ffi::c_double,
        ReVk: *mut ::core::ffi::c_double,
        ImVk: *mut ::core::ffi::c_double,
        ReRhoAtomk: *mut ::core::ffi::c_double,
        ImRhoAtomk: *mut ::core::ffi::c_double,
    );
    fn Get_Value_inReal(
        complex_flag: ::core::ffi::c_int,
        ReVr: *mut ::core::ffi::c_double,
        ImVr: *mut ::core::ffi::c_double,
        ReVk: *mut ::core::ffi::c_double,
        ImVk: *mut ::core::ffi::c_double,
    );
    fn Eigen_lapack3(
        a: *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn largest(a: ::core::ffi::c_double, b: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sgn(nu: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn Get_Value_inReal2D(
        complex_flag: ::core::ffi::c_int,
        ReVr: *mut ::core::ffi::c_double,
        ImVr: *mut ::core::ffi::c_double,
        ReVk: *mut ::core::ffi::c_double,
        ImVk: *mut ::core::ffi::c_double,
    );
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
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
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

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const maxima_step: ::core::ffi::c_double = 10000000.0f64;
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
#[allow(unused_macros)]
macro_rules! MIN {
    ($a:expr, $b:expr) => {
        if ($a) < ($b) {
            ($a)
        } else {
            ($b)
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn DIIS_Mixing_Rhok(
    mut SCF_iter: ::core::ffi::c_int,
    mut Mix_wgt: ::core::ffi::c_double,
    mut ReRhok: *mut *mut *mut ::core::ffi::c_double,
    mut ImRhok: *mut *mut *mut ::core::ffi::c_double,
    mut Residual_ReRhok: *mut *mut ::core::ffi::c_double,
    mut Residual_ImRhok: *mut *mut ::core::ffi::c_double,
    mut ReVk: *mut ::core::ffi::c_double,
    mut ImVk: *mut ::core::ffi::c_double,
    mut ReRhoAtomk: *mut ::core::ffi::c_double,
    mut ImRhoAtomk: *mut ::core::ffi::c_double,
) {
    if CGlobals::Solver != 4 as ::core::ffi::c_int
        || CGlobals::TRAN_Poisson_flag == 2 as ::core::ffi::c_int
    {
        'port_c_scope_9960: {
            DIIS_Mixing_Rhok_Normal(
                SCF_iter,
                Mix_wgt,
                ReRhok,
                ImRhok,
                Residual_ReRhok,
                Residual_ImRhok,
                ReVk,
                ImVk,
                ReRhoAtomk,
                ImRhoAtomk,
            );
        }
    } else if CGlobals::Solver == 4 as ::core::ffi::c_int {
        'port_c_scope_9963: {
            DIIS_Mixing_Rhok_NEGF(
                SCF_iter,
                Mix_wgt,
                ReRhok,
                ImRhok,
                Residual_ReRhok,
                Residual_ImRhok,
                ReVk,
                ImVk,
                ReRhoAtomk,
                ImRhoAtomk,
            );
        }
    }
}
unsafe extern "C" fn DIIS_Mixing_Rhok_Normal(
    mut SCF_iter: ::core::ffi::c_int,
    mut Mix_wgt: ::core::ffi::c_double,
    mut ReRhok: *mut *mut *mut ::core::ffi::c_double,
    mut ImRhok: *mut *mut *mut ::core::ffi::c_double,
    mut Residual_ReRhok: *mut *mut ::core::ffi::c_double,
    mut Residual_ImRhok: *mut *mut ::core::ffi::c_double,
    mut ReVk: *mut ::core::ffi::c_double,
    mut ImVk: *mut ::core::ffi::c_double,
    mut ReRhoAtomk: *mut ::core::ffi::c_double,
    mut ImRhoAtomk: *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut NumMix: ::core::ffi::c_int = 0;
    let mut NumSlide: ::core::ffi::c_int = 0;
    let mut SCFi: ::core::ffi::c_int = 0;
    let mut SCFj: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut kk2: ::core::ffi::c_int = 0;
    let mut pSCF_iter: ::core::ffi::c_int = 0;
    let mut size_Re_OptRhok: ::core::ffi::c_int = 0;
    let mut size_Kerker_weight: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut flag_nan: ::core::ffi::c_int = 0;
    let mut refiter: ::core::ffi::c_int = 0;
    let mut po3: ::core::ffi::c_int = 0;
    let mut po4: ::core::ffi::c_int = 0;
    let mut refiter2: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut K: ::core::ffi::c_int = 0;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut scale: ::core::ffi::c_double = 0.;
    let mut be: ::core::ffi::c_double = 0.;
    let mut alden: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alden0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut gradF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut IA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut My_NMat: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut NMat: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut beta: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut itmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut im1: ::core::ffi::c_double = 0.;
    let mut im2: ::core::ffi::c_double = 0.;
    let mut re1: ::core::ffi::c_double = 0.;
    let mut re2: ::core::ffi::c_double = 0.;
    let mut OptRNorm: ::core::ffi::c_double = 0.;
    let mut My_OptRNorm: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut dum1: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut bunsi: ::core::ffi::c_double = 0.;
    let mut bunbo: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut coef_OptRho: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut G2: ::core::ffi::c_double = 0.;
    let mut G12: ::core::ffi::c_double = 0.;
    let mut G22: ::core::ffi::c_double = 0.;
    let mut G32: ::core::ffi::c_double = 0.;
    let mut F: ::core::ffi::c_double = 0.;
    let mut F0: ::core::ffi::c_double = 0.;
    let mut Min_Weight: ::core::ffi::c_double = 0.;
    let mut Max_Weight: ::core::ffi::c_double = 0.;
    let mut G0: ::core::ffi::c_double = 0.;
    let mut G02: ::core::ffi::c_double = 0.;
    let mut G02p: ::core::ffi::c_double = 0.;
    let mut weight: ::core::ffi::c_double = 0.;
    let mut wgt0: ::core::ffi::c_double = 0.;
    let mut wgt1: ::core::ffi::c_double = 0.;
    let mut sk1: ::core::ffi::c_double = 0.;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut Re_OptRhok: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Im_OptRhok: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Kerker_weight: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut nanchar: [::core::ffi::c_char; 300] = [0; 300];
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    let mut Nthrds0: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    G12 = CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    G22 = CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    G32 = CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    if G12 < G22 {
        G0 = G12;
    } else {
        G0 = G22;
    }
    if G32 < G0 {
        G0 = G32;
    }
    G0 = sqrt(G0);
    G02 = CGlobals::Kerker_factor * CGlobals::Kerker_factor * G0 * G0;
    G02p = 0.1f64 * CGlobals::Kerker_factor * G0 * (0.1f64 * CGlobals::Kerker_factor * G0);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spinmax = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        spinmax = 2 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        spinmax = 3 as ::core::ffi::c_int;
    }
    alden = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    alden0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    gradF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    My_NMat = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    NMat = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15698: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_20332: {
                let fresh6 = &raw mut *A.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    IA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15700: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_20284: {
                let fresh7 = &raw mut *IA.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    size_Re_OptRhok = spinmax * CGlobals::My_NumGridB_CB;
    Re_OptRhok = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15703: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_20238: {
                let fresh8 = &raw mut *Re_OptRhok.offset(spin as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    Im_OptRhok = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15705: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_20199: {
                let fresh9 = &raw mut *Im_OptRhok.offset(spin as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    size_Kerker_weight = CGlobals::My_NumGridB_CB;
    Kerker_weight = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_NumGridB_CB as size_t),
    ) as *mut ::core::ffi::c_double;
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    N2D = CGlobals::Ngrid3 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid1;
    'port_c_scope_15711: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::My_NumGridB_CB {
            'port_c_scope_19808: {
                GN = k + GNs;
                k3 = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid1);
                k2 = (GN - k3 * CGlobals::Ngrid2 * CGlobals::Ngrid1) / CGlobals::Ngrid1;
                k1 = GN - k3 * CGlobals::Ngrid2 * CGlobals::Ngrid1 - k2 * CGlobals::Ngrid1;
                if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                    sk1 = k1 as ::core::ffi::c_double;
                } else {
                    sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                }
                if k2 < CGlobals::Ngrid2 / 2 as ::core::ffi::c_int {
                    sk2 = k2 as ::core::ffi::c_double;
                } else {
                    sk2 = (k2 - CGlobals::Ngrid2) as ::core::ffi::c_double;
                }
                if k3 < CGlobals::Ngrid3 / 2 as ::core::ffi::c_int {
                    sk3 = k3 as ::core::ffi::c_double;
                } else {
                    sk3 = (k3 - CGlobals::Ngrid3) as ::core::ffi::c_double;
                }
                Gx = sk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + sk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                Gy = sk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + sk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                Gz = sk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + sk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                G2 = Gx * Gx + Gy * Gy + Gz * Gz;
                if k1 == 0 as ::core::ffi::c_int
                    && k2 == 0 as ::core::ffi::c_int
                    && k3 == 0 as ::core::ffi::c_int
                {
                    weight = 0.5f64;
                } else {
                    weight = (G2 + G02) / (G2 + G02p);
                }
                *Kerker_weight.offset(k as isize) = sqrt(weight);
            }
            k += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_19788: {
            dtime(&raw mut Etime1);
            time1 = Etime1 - Stime1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_16342: {
            if firsttime != 0 {
                'port_c_scope_19723: {
                    PrintMemory(
                        b"DIIS_Mixing_Rhok: Re_OptRhok\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(size_Re_OptRhok as usize)
                            as ::core::ffi::c_long,
                        NULL.cast(),
                    );
                    PrintMemory(
                        b"DIIS_Mixing_Rhok: Im_OptRhok\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(size_Re_OptRhok as usize)
                            as ::core::ffi::c_long,
                        NULL.cast(),
                    );
                    PrintMemory(
                        b"DIIS_Mixing_Rhok: Kerker_weight\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(size_Kerker_weight as usize)
                            as ::core::ffi::c_long,
                        NULL.cast(),
                    );
                    firsttime = 0 as ::core::ffi::c_int;
                }
            }
            Kerker_Mixing_Rhok(
                0 as ::core::ffi::c_int,
                1.00f64,
                ReRhok,
                ImRhok,
                Residual_ReRhok,
                Residual_ImRhok,
                ReVk,
                ImVk,
                ReRhoAtomk,
                ImRhoAtomk,
            );
        }
    } else if SCF_iter == 2 as ::core::ffi::c_int {
        'port_c_scope_16345: {
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_19437: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_19563: {
                        'port_c_scope_19564: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::My_NumGridB_CB {
                                'port_c_scope_19568: {
                                    *(*Residual_ReRhok.offset(spin as isize)).offset(
                                        (2 as ::core::ffi::c_int * CGlobals::My_NumGridB_CB + k)
                                            as isize,
                                    ) = (*(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize)
                                        - *(*(*ReRhok.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize))
                                        * *Kerker_weight.offset(k as isize);
                                    *(*Residual_ImRhok.offset(spin as isize)).offset(
                                        (2 as ::core::ffi::c_int * CGlobals::My_NumGridB_CB + k)
                                            as isize,
                                    ) = (*(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize)
                                        - *(*(*ImRhok.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize))
                                        * *Kerker_weight.offset(k as isize);
                                }
                                k += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_19543: {
                    dtime(&raw mut Etime1);
                    time2 = Etime1 - Stime1;
                }
            }
            'port_c_scope_19439: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_19466: {
                        'port_c_scope_19467: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::My_NumGridB_CB {
                                'port_c_scope_19471: {
                                    *(*(*ReRhok.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize) = *(*(*ReRhok
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(spin as isize))
                                    .offset(k as isize);
                                    *(*(*ImRhok.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize) = *(*(*ImRhok
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(spin as isize))
                                    .offset(k as isize);
                                }
                                k += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            Kerker_Mixing_Rhok(
                0 as ::core::ffi::c_int,
                CGlobals::Mixing_weight,
                ReRhok,
                ImRhok,
                Residual_ReRhok,
                Residual_ImRhok,
                ReVk,
                ImVk,
                ReRhoAtomk,
                ImRhoAtomk,
            );
        }
    } else {
        'port_c_scope_16346: {
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_16348: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_19307: {
                        'port_c_scope_19308: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::My_NumGridB_CB {
                                'port_c_scope_19312: {
                                    *(*Residual_ReRhok.offset(spin as isize))
                                        .offset((CGlobals::My_NumGridB_CB + k) as isize) =
                                        (*(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize)
                                            - *(*(*ReRhok
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize))
                                            * *Kerker_weight.offset(k as isize);
                                    *(*Residual_ImRhok.offset(spin as isize))
                                        .offset((CGlobals::My_NumGridB_CB + k) as isize) =
                                        (*(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize)
                                            - *(*(*ImRhok
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize))
                                            * *Kerker_weight.offset(k as isize);
                                }
                                k += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_19287: {
                    dtime(&raw mut Etime1);
                    time3 = Etime1 - Stime1;
                }
            }
            if (SCF_iter - 1 as ::core::ffi::c_int) < CGlobals::Num_Mixing_pDM {
                'port_c_scope_19252: {
                    NumMix = SCF_iter - 1 as ::core::ffi::c_int;
                    NumSlide = NumMix + 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_19253: {
                    NumMix = CGlobals::Num_Mixing_pDM;
                    NumSlide = NumMix;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_16352: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                    * CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                {
                    *My_NMat.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            'port_c_scope_16353: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_19093: {
                        M = NumMix + 1 as ::core::ffi::c_int;
                        N = NumMix + 1 as ::core::ffi::c_int;
                        K = CGlobals::My_NumGridB_CB;
                        alpha = 1.0f64;
                        beta = 1.0f64;
                        dgemm_(
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut M,
                            &raw mut N,
                            &raw mut K,
                            &raw mut alpha,
                            *Residual_ReRhok.offset(spin as isize),
                            &raw mut K,
                            *Residual_ReRhok.offset(spin as isize),
                            &raw mut K,
                            &raw mut beta,
                            My_NMat,
                            &raw mut M,
                        );
                        dgemm_(
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut M,
                            &raw mut N,
                            &raw mut K,
                            &raw mut alpha,
                            *Residual_ImRhok.offset(spin as isize),
                            &raw mut K,
                            *Residual_ImRhok.offset(spin as isize),
                            &raw mut K,
                            &raw mut beta,
                            My_NMat,
                            &raw mut M,
                        );
                    }
                    spin += 1;
                }
            }
            MPI_Allreduce(
                My_NMat as *const ::core::ffi::c_void,
                NMat as *mut ::core::ffi::c_void,
                (NumMix + 1 as ::core::ffi::c_int) * (NumMix + 1 as ::core::ffi::c_int),
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            'port_c_scope_16355: {
                i = 0 as ::core::ffi::c_int;
                while i < NumMix {
                    'port_c_scope_18999: {
                        'port_c_scope_19000: {
                            j = 0 as ::core::ffi::c_int;
                            while j < NumMix {
                                'port_c_scope_19004: {
                                    *(*A.offset(i as isize)).offset(j as isize) = *NMat.offset(
                                        ((i + 1 as ::core::ffi::c_int)
                                            * (NumMix + 1 as ::core::ffi::c_int)
                                            + (j + 1 as ::core::ffi::c_int))
                                            as isize,
                                    );
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_18979: {
                    dtime(&raw mut Etime1);
                    time4 = Etime1 - Stime1;
                }
            }
            'port_c_scope_16357: {
                i = 4 as ::core::ffi::c_int;
                while 1 as ::core::ffi::c_int <= i {
                    'port_c_scope_18940: {
                        CGlobals::NormRD[i as usize] =
                            CGlobals::NormRD[(i - 1 as ::core::ffi::c_int) as usize];
                        CGlobals::History_Uele[i as usize] =
                            CGlobals::History_Uele[(i - 1 as ::core::ffi::c_int) as usize];
                    }
                    i -= 1;
                }
            }
            CGlobals::NormRD[0 as ::core::ffi::c_int as usize] = *(*A
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
                / CGlobals::Ngrid1 as ::core::ffi::c_double
                / CGlobals::Ngrid2 as ::core::ffi::c_double
                / CGlobals::Ngrid3 as ::core::ffi::c_double
                / spinmax as ::core::ffi::c_double;
            CGlobals::History_Uele[0 as ::core::ffi::c_int as usize] = CGlobals::Uele;
            'port_c_scope_16360: {
                SCFi = 1 as ::core::ffi::c_int;
                while SCFi <= NumMix {
                    'port_c_scope_18862: {
                        *(*A.offset((SCFi - 1 as ::core::ffi::c_int) as isize))
                            .offset(NumMix as isize) = -1.0f64;
                        *(*A.offset(NumMix as isize))
                            .offset((SCFi - 1 as ::core::ffi::c_int) as isize) = -1.0f64;
                    }
                    SCFi += 1;
                }
            }
            *(*A.offset(NumMix as isize)).offset(NumMix as isize) = 0.0f64;
            Inverse(NumMix, A, IA);
            'port_c_scope_16363: {
                SCFi = 1 as ::core::ffi::c_int;
                while SCFi <= NumMix {
                    'port_c_scope_18810: {
                        *alden.offset(SCFi as isize) = -*(*IA
                            .offset((SCFi - 1 as ::core::ffi::c_int) as isize))
                        .offset(NumMix as isize);
                    }
                    SCFi += 1;
                }
            }
            flag_nan = 0 as ::core::ffi::c_int;
            'port_c_scope_16365: {
                SCFi = 1 as ::core::ffi::c_int;
                while SCFi <= NumMix {
                    'port_c_scope_18719: {
                        sprintf(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                            *alden.offset(SCFi as isize),
                        );
                        if strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"nan\0" as *const u8 as *const ::core::ffi::c_char,
                        ) != NULL.cast()
                            || strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                            ) != NULL.cast()
                            || strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                            ) != NULL.cast()
                            || strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
                            ) != NULL.cast()
                        {
                            'port_c_scope_18723: {
                                flag_nan = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    SCFi += 1;
                }
            }
            if flag_nan == 1 as ::core::ffi::c_int {
                'port_c_scope_18675: {
                    'port_c_scope_18676: {
                        SCFi = 1 as ::core::ffi::c_int;
                        while SCFi <= NumMix {
                            'port_c_scope_18694: {
                                *alden.offset(SCFi as isize) = 0.0f64;
                            }
                            SCFi += 1;
                        }
                    }
                    *alden.offset(1 as ::core::ffi::c_int as isize) = 0.1f64;
                    *alden.offset(2 as ::core::ffi::c_int as isize) = 0.9f64;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_16368: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_18619: {
                        'port_c_scope_18620: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::My_NumGridB_CB {
                                'port_c_scope_18624: {
                                    *(*Re_OptRhok.offset(spin as isize)).offset(k as isize) =
                                        0.0f64;
                                    *(*Im_OptRhok.offset(spin as isize)).offset(k as isize) =
                                        0.0f64;
                                }
                                k += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            'port_c_scope_16369: {
                pSCF_iter = 1 as ::core::ffi::c_int;
                while pSCF_iter <= NumMix {
                    'port_c_scope_18168: {
                        tmp0 = *alden.offset(pSCF_iter as isize);
                        p0 = pSCF_iter * CGlobals::My_NumGridB_CB;
                        crate::port_openmp::parallel(&|| 'port_c_scope_18171: {
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut k: ::core::ffi::c_int = 0;
                            OMPID = omp_get_thread_num();
                            Nthrds = omp_get_num_threads();
                            if spinmax == 1 as ::core::ffi::c_int {
                                'port_c_scope_18177: {
                                    'port_c_scope_18501: {
                                        k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;
                                        while k < CGlobals::My_NumGridB_CB
                                            * (OMPID + 1 as ::core::ffi::c_int)
                                            / Nthrds
                                        {
                                            'port_c_scope_18505: {
                                                *(*Re_OptRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ReRhok
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Im_OptRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ImRhok
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            } else if spinmax == 2 as ::core::ffi::c_int {
                                'port_c_scope_18180: {
                                    'port_c_scope_18369: {
                                        k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;
                                        while k < CGlobals::My_NumGridB_CB
                                            * (OMPID + 1 as ::core::ffi::c_int)
                                            / Nthrds
                                        {
                                            'port_c_scope_18373: {
                                                *(*Re_OptRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ReRhok
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Im_OptRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ImRhok
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Re_OptRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ReRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Im_OptRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ImRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            } else if spinmax == 3 as ::core::ffi::c_int {
                                'port_c_scope_18183: {
                                    'port_c_scope_18184: {
                                        k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;
                                        while k < CGlobals::My_NumGridB_CB
                                            * (OMPID + 1 as ::core::ffi::c_int)
                                            / Nthrds
                                        {
                                            'port_c_scope_18188: {
                                                *(*Re_OptRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ReRhok
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Im_OptRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ImRhok
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Re_OptRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ReRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Im_OptRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ImRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Re_OptRhok
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ReRhok
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                                *(*Im_OptRhok
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(k as isize) += tmp0
                                                    * *(*Residual_ImRhok
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset((p0 + k) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            }
                        });
                    }
                    pSCF_iter += 1;
                }
            }
            if 1.0e-2f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize] {
                coef_OptRho = 0.5f64;
            } else if 1.0e-4f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-2f64
            {
                coef_OptRho = 0.6f64;
            } else if 1.0e-6f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-4f64
            {
                coef_OptRho = 0.7f64;
            } else if 1.0e-8f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-6f64
            {
                coef_OptRho = 0.8f64;
            } else if 1.0e-10f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-8f64
            {
                coef_OptRho = 0.9f64;
            } else {
                coef_OptRho = 1.0f64;
            }
            if SCF_iter % CGlobals::EveryPulay_SCF == 0 as ::core::ffi::c_int {
                'port_c_scope_16601: {
                    CGlobals::Mixing_weight = 0.1f64 * CGlobals::Max_Mixing_weight;
                    if CGlobals::Mixing_weight < CGlobals::Min_Mixing_weight {
                        CGlobals::Mixing_weight = CGlobals::Min_Mixing_weight;
                    }
                    'port_c_scope_17203: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_17996: {
                                'port_c_scope_17997: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::My_NumGridB_CB {
                                        'port_c_scope_18001: {
                                            *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = 0.0f64;
                                            *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = 0.0f64;
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    'port_c_scope_17204: {
                        pSCF_iter = 1 as ::core::ffi::c_int;
                        while pSCF_iter <= NumMix {
                            'port_c_scope_17501: {
                                tmp0 = *alden.offset(pSCF_iter as isize);
                                crate::port_openmp::parallel(&|| 'port_c_scope_17503: {
                                    let mut OMPID: ::core::ffi::c_int = 0;
                                    let mut Nthrds: ::core::ffi::c_int = 0;
                                    let mut k: ::core::ffi::c_int = 0;
                                    OMPID = omp_get_thread_num();
                                    Nthrds = omp_get_num_threads();
                                    if spinmax == 1 as ::core::ffi::c_int {
                                        'port_c_scope_17509: {
                                            'port_c_scope_17873: {
                                                k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;
                                                while k < CGlobals::My_NumGridB_CB
                                                    * (OMPID + 1 as ::core::ffi::c_int)
                                                    / Nthrds
                                                {
                                                    'port_c_scope_17877: {
                                                        *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ReRhok.offset(pSCF_iter as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ImRhok.offset(pSCF_iter as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    } else if spinmax == 2 as ::core::ffi::c_int {
                                        'port_c_scope_17512: {
                                            'port_c_scope_17725: {
                                                k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;
                                                while k < CGlobals::My_NumGridB_CB
                                                    * (OMPID + 1 as ::core::ffi::c_int)
                                                    / Nthrds
                                                {
                                                    'port_c_scope_17729: {
                                                        *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ReRhok.offset(pSCF_iter as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ImRhok.offset(pSCF_iter as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ReRhok.offset(pSCF_iter as isize))
                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ImRhok.offset(pSCF_iter as isize))
                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    } else if spinmax == 3 as ::core::ffi::c_int {
                                        'port_c_scope_17515: {
                                            'port_c_scope_17516: {
                                                k = CGlobals::My_NumGridB_CB * OMPID / Nthrds;
                                                while k < CGlobals::My_NumGridB_CB
                                                    * (OMPID + 1 as ::core::ffi::c_int)
                                                    / Nthrds
                                                {
                                                    'port_c_scope_17520: {
                                                        *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ReRhok.offset(pSCF_iter as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ImRhok.offset(pSCF_iter as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ReRhok.offset(pSCF_iter as isize))
                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ImRhok.offset(pSCF_iter as isize))
                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ReRhok.offset(pSCF_iter as isize))
                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                        *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                            .offset(k as isize)
                                                            += tmp0
                                                                * *(*(*ImRhok.offset(pSCF_iter as isize))
                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                    .offset(k as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    }
                                });
                            }
                            pSCF_iter += 1;
                        }
                    }
                    'port_c_scope_17205: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_17230: {
                                'port_c_scope_17231: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::My_NumGridB_CB {
                                        'port_c_scope_17235: {
                                            if 1.0f64
                                                < CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                                            {
                                                weight = 1.0f64
                                                    / (*Kerker_weight.offset(k as isize)
                                                        * *Kerker_weight.offset(k as isize));
                                            } else {
                                                weight = 1.0f64 / *Kerker_weight.offset(k as isize);
                                            }
                                            *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) += coef_OptRho
                                                * *(*Re_OptRhok.offset(spin as isize))
                                                    .offset(k as isize)
                                                * weight;
                                            *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) += coef_OptRho
                                                * *(*Im_OptRhok.offset(spin as isize))
                                                    .offset(k as isize)
                                                * weight;
                                            tmp0 = *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize)
                                                - *(*(*ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                            tmp1 = *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize)
                                                - *(*(*ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                            if maxima_step < fabs(tmp0) + fabs(tmp1) {
                                                'port_c_scope_17243: {
                                                    *(*(*ReRhok.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(spin as isize))
                                                    .offset(k as isize) = sgn(tmp0) * maxima_step
                                                        + *(*(*ReRhok.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(spin as isize))
                                                        .offset(k as isize);
                                                    *(*(*ImRhok.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(spin as isize))
                                                    .offset(k as isize) = sgn(tmp1) * maxima_step
                                                        + *(*(*ImRhok.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(spin as isize))
                                                        .offset(k as isize);
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    if measure_time == 1 as ::core::ffi::c_int {
                        'port_c_scope_17208: {
                            dtime(&raw mut Etime1);
                            time5 = Etime1 - Stime1;
                        }
                    }
                }
            } else {
                'port_c_scope_16602: {
                    Min_Weight = CGlobals::Min_Mixing_weight;
                    Max_Weight = CGlobals::Max_Mixing_weight;
                    if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        == sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_16769: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        - CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_17092: {
                                    if Min_Weight < tmp0 {
                                        'port_c_scope_17104: {
                                            CGlobals::Mixing_weight = tmp0;
                                        }
                                    } else {
                                        'port_c_scope_17105: {
                                            CGlobals::Mixing_weight = Min_Weight;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_17093: {
                                    CGlobals::Mixing_weight = Max_Weight;
                                    CGlobals::SCF_RENZOKU += 1;
                                }
                            }
                        }
                    } else if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        == sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_16772: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        + CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_16994: {
                                    if Min_Weight < tmp0 {
                                        CGlobals::Mixing_weight = tmp0;
                                    } else {
                                        CGlobals::Mixing_weight = Min_Weight;
                                    }
                                }
                            } else {
                                CGlobals::Mixing_weight = Max_Weight;
                            }
                            CGlobals::SCF_RENZOKU = -(1 as ::core::ffi::c_int);
                        }
                    } else if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        != sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_16775: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        - CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_16887: {
                                    if Min_Weight < tmp0 {
                                        CGlobals::Mixing_weight = tmp0;
                                    } else {
                                        CGlobals::Mixing_weight = Min_Weight;
                                    }
                                }
                            } else {
                                'port_c_scope_16888: {
                                    CGlobals::Mixing_weight = Max_Weight;
                                    CGlobals::SCF_RENZOKU += 1;
                                }
                            }
                        }
                    } else if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        != sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_16778: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        + CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_16787: {
                                    if Min_Weight < tmp0 {
                                        CGlobals::Mixing_weight = tmp0;
                                    } else {
                                        CGlobals::Mixing_weight = Min_Weight;
                                    }
                                }
                            } else {
                                CGlobals::Mixing_weight = Max_Weight;
                            }
                            CGlobals::SCF_RENZOKU = -(1 as ::core::ffi::c_int);
                        }
                    }
                    Mix_wgt = CGlobals::Mixing_weight;
                    'port_c_scope_16607: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_16611: {
                                'port_c_scope_16612: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::My_NumGridB_CB {
                                        'port_c_scope_16616: {
                                            weight = 1.0f64
                                                / (*Kerker_weight.offset(k as isize)
                                                    * *Kerker_weight.offset(k as isize));
                                            wgt0 = Mix_wgt * weight;
                                            wgt1 = 1.0f64 - wgt0;
                                            *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = wgt0
                                                * *(*(*ReRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize)
                                                + wgt1
                                                    * *(*(*ReRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(spin as isize))
                                                    .offset(k as isize);
                                            *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = wgt0
                                                * *(*(*ImRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize)
                                                + wgt1
                                                    * *(*(*ImRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(spin as isize))
                                                    .offset(k as isize);
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
            }
            'port_c_scope_16372: {
                pSCF_iter = CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                    - 1 as ::core::ffi::c_int;
                while (0 as ::core::ffi::c_int) < pSCF_iter {
                    'port_c_scope_16497: {
                        'port_c_scope_16498: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinmax {
                                'port_c_scope_16502: {
                                    'port_c_scope_16503: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::My_NumGridB_CB {
                                            'port_c_scope_16507: {
                                                *(*(*ReRhok.offset(pSCF_iter as isize))
                                                    .offset(spin as isize))
                                                .offset(k as isize) = *(*(*ReRhok.offset(
                                                    (pSCF_iter - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                                *(*(*ImRhok.offset(pSCF_iter as isize))
                                                    .offset(spin as isize))
                                                .offset(k as isize) = *(*(*ImRhok.offset(
                                                    (pSCF_iter - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                    pSCF_iter -= 1;
                }
            }
            'port_c_scope_16373: {
                pSCF_iter = CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                    - 1 as ::core::ffi::c_int;
                while (0 as ::core::ffi::c_int) < pSCF_iter {
                    'port_c_scope_16377: {
                        p0 = pSCF_iter * CGlobals::My_NumGridB_CB;
                        p1 = (pSCF_iter - 1 as ::core::ffi::c_int) * CGlobals::My_NumGridB_CB;
                        'port_c_scope_16380: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinmax {
                                'port_c_scope_16384: {
                                    'port_c_scope_16385: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::My_NumGridB_CB {
                                            'port_c_scope_16389: {
                                                *(*Residual_ReRhok.offset(spin as isize))
                                                    .offset((p0 + k) as isize) =
                                                    *(*Residual_ReRhok.offset(spin as isize))
                                                        .offset((p1 + k) as isize);
                                                *(*Residual_ImRhok.offset(spin as isize))
                                                    .offset((p0 + k) as isize) =
                                                    *(*Residual_ImRhok.offset(spin as isize))
                                                        .offset((p1 + k) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                    pSCF_iter -= 1;
                }
            }
        }
    }
    tmp0 = 1.0f64
        / CGlobals::Ngrid1 as ::core::ffi::c_double
        / CGlobals::Ngrid2 as ::core::ffi::c_double
        / CGlobals::Ngrid3 as ::core::ffi::c_double;
    'port_c_scope_15715: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_16104: {
                'port_c_scope_16105: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::My_NumGridB_CB {
                        'port_c_scope_16269: {
                            *ReVk.offset(k as isize) = *(*(*ReRhok
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(spin as isize))
                            .offset(k as isize);
                            *ImVk.offset(k as isize) = *(*(*ImRhok
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(spin as isize))
                            .offset(k as isize);
                        }
                        k += 1;
                    }
                }
                if spin == 0 as ::core::ffi::c_int || spin == 1 as ::core::ffi::c_int {
                    'port_c_scope_16108: {
                        Get_Value_inReal(
                            0 as ::core::ffi::c_int,
                            *CGlobals::Density_Grid_B.offset(spin as isize),
                            *CGlobals::Density_Grid_B.offset(spin as isize),
                            ReVk,
                            ImVk,
                        );
                        'port_c_scope_16201: {
                            BN_AB = 0 as ::core::ffi::c_int;
                            while BN_AB < CGlobals::My_NumGridB_AB {
                                'port_c_scope_16205: {
                                    *(*CGlobals::Density_Grid_B.offset(spin as isize))
                                        .offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                                        .offset(spin as isize))
                                    .offset(BN_AB as isize)
                                        * tmp0;
                                }
                                BN_AB += 1;
                            }
                        }
                    }
                } else if spin == 2 as ::core::ffi::c_int {
                    'port_c_scope_16111: {
                        Get_Value_inReal(
                            1 as ::core::ffi::c_int,
                            *CGlobals::Density_Grid_B.offset(2 as ::core::ffi::c_int as isize),
                            *CGlobals::Density_Grid_B.offset(3 as ::core::ffi::c_int as isize),
                            ReVk,
                            ImVk,
                        );
                        'port_c_scope_16113: {
                            BN_AB = 0 as ::core::ffi::c_int;
                            while BN_AB < CGlobals::My_NumGridB_AB {
                                'port_c_scope_16117: {
                                    *(*CGlobals::Density_Grid_B
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(BN_AB as isize)
                                        * tmp0;
                                    *(*CGlobals::Density_Grid_B
                                        .offset(3 as ::core::ffi::c_int as isize))
                                    .offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                                        .offset(3 as ::core::ffi::c_int as isize))
                                    .offset(BN_AB as isize)
                                        * tmp0;
                                }
                                BN_AB += 1;
                            }
                        }
                    }
                }
            }
            spin += 1;
        }
    }
    Density_Grid_Copy_B2D(CGlobals::Density_Grid_B);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_15930: {
            'port_c_scope_16024: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::My_NumGridB_CB {
                    'port_c_scope_16028: {
                        *ReVk.offset(k as isize) = 2.0f64
                            * *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(k as isize)
                            - *ReRhoAtomk.offset(k as isize);
                        *ImVk.offset(k as isize) = 2.0f64
                            * *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(k as isize)
                            - *ImRhoAtomk.offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    } else {
        'port_c_scope_15931: {
            'port_c_scope_15932: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::My_NumGridB_CB {
                    'port_c_scope_15936: {
                        *ReVk.offset(k as isize) = *(*(*ReRhok
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .offset(k as isize)
                            + *(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(k as isize)
                            - *ReRhoAtomk.offset(k as isize);
                        *ImVk.offset(k as isize) = *(*(*ImRhok
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .offset(k as isize)
                            + *(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(k as isize)
                            - *ImRhoAtomk.offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_15905: {
            printf(
                b"time1=%12.6f time2=%12.6f time3=%12.6f time4=%12.6f time5=%12.6f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                time1,
                time2,
                time3,
                time4,
                time5,
            );
        }
    }
    free(Kerker_weight as *mut ::core::ffi::c_void);
    'port_c_scope_15720: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_15877: {
                free(*Im_OptRhok.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Im_OptRhok as *mut ::core::ffi::c_void);
    'port_c_scope_15722: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_15845: {
                free(*Re_OptRhok.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Re_OptRhok as *mut ::core::ffi::c_void);
    'port_c_scope_15724: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_15812: {
                free(*IA.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(IA as *mut ::core::ffi::c_void);
    'port_c_scope_15726: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_15778: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    free(NMat as *mut ::core::ffi::c_void);
    free(My_NMat as *mut ::core::ffi::c_void);
    free(gradF as *mut ::core::ffi::c_void);
    free(alden0 as *mut ::core::ffi::c_void);
    free(alden as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn DIIS_Mixing_Rhok_NEGF(
    mut SCF_iter: ::core::ffi::c_int,
    mut Mix_wgt: ::core::ffi::c_double,
    mut ReRhok: *mut *mut *mut ::core::ffi::c_double,
    mut ImRhok: *mut *mut *mut ::core::ffi::c_double,
    mut Residual_ReRhok: *mut *mut ::core::ffi::c_double,
    mut Residual_ImRhok: *mut *mut ::core::ffi::c_double,
    mut ReVk: *mut ::core::ffi::c_double,
    mut ImVk: *mut ::core::ffi::c_double,
    mut ReRhoAtomk: *mut ::core::ffi::c_double,
    mut ImRhoAtomk: *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut NumMix: ::core::ffi::c_int = 0;
    let mut NumSlide: ::core::ffi::c_int = 0;
    let mut SCFi: ::core::ffi::c_int = 0;
    let mut SCFj: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut kk2: ::core::ffi::c_int = 0;
    let mut pSCF_iter: ::core::ffi::c_int = 0;
    let mut size_Re_OptRhok: ::core::ffi::c_int = 0;
    let mut size_Kerker_weight: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut flag_nan: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut K: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut alden: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut beta: ::core::ffi::c_double = 0.;
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut My_A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut IA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut My_A_thrds: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut My_NMat: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut NMat: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut itmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut im1: ::core::ffi::c_double = 0.;
    let mut im2: ::core::ffi::c_double = 0.;
    let mut re1: ::core::ffi::c_double = 0.;
    let mut re2: ::core::ffi::c_double = 0.;
    let mut OptRNorm: ::core::ffi::c_double = 0.;
    let mut My_OptRNorm: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut wt: ::core::ffi::c_double = 0.;
    let mut dum1: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut bunsi: ::core::ffi::c_double = 0.;
    let mut bunbo: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut coef_OptRho: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut G2: ::core::ffi::c_double = 0.;
    let mut G12: ::core::ffi::c_double = 0.;
    let mut G22: ::core::ffi::c_double = 0.;
    let mut G32: ::core::ffi::c_double = 0.;
    let mut Min_Weight: ::core::ffi::c_double = 0.;
    let mut Q: ::core::ffi::c_double = 0.;
    let mut sumL: ::core::ffi::c_double = 0.;
    let mut sumR: ::core::ffi::c_double = 0.;
    let mut Max_Weight: ::core::ffi::c_double = 0.;
    let mut G0: ::core::ffi::c_double = 0.;
    let mut G02: ::core::ffi::c_double = 0.;
    let mut G02p: ::core::ffi::c_double = 0.;
    let mut weight: ::core::ffi::c_double = 0.;
    let mut wgt0: ::core::ffi::c_double = 0.;
    let mut wgt1: ::core::ffi::c_double = 0.;
    let mut sk1: ::core::ffi::c_double = 0.;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut Re_OptRhok: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Im_OptRhok: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Kerker_weight: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut nanchar: [::core::ffi::c_char; 300] = [0; 300];
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nloop: ::core::ffi::c_int = 0;
    let mut Nthrds0: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    G22 = CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    G32 = CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    if G22 < G32 {
        G0 = G22;
    } else {
        G0 = G32;
    }
    G0 = sqrt(G0);
    G02 = CGlobals::Kerker_factor * CGlobals::Kerker_factor * G0 * G0;
    G02p = 0.1f64 * CGlobals::Kerker_factor * G0 * (0.1f64 * CGlobals::Kerker_factor * G0);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spinmax = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        spinmax = 2 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        spinmax = 3 as ::core::ffi::c_int;
    }
    alden = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    My_NMat = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    NMat = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10040: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_15266: {
                let fresh0 = &raw mut *A.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    My_A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10042: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_15218: {
                let fresh1 = &raw mut *My_A.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    IA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10044: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_15170: {
                let fresh2 = &raw mut *IA.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    size_Re_OptRhok = spinmax * CGlobals::My_NumGridB_CB;
    Re_OptRhok = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10047: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_15100: {
                let fresh3 = &raw mut *Re_OptRhok.offset(spin as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_15102: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::My_NumGridB_CB {
                        *(*Re_OptRhok.offset(spin as isize)).offset(k as isize) = 0.0f64;
                        k += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    Im_OptRhok = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10049: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_15037: {
                let fresh4 = &raw mut *Im_OptRhok.offset(spin as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_15039: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::My_NumGridB_CB {
                        *(*Im_OptRhok.offset(spin as isize)).offset(k as isize) = 0.0f64;
                        k += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    size_Kerker_weight = CGlobals::My_NumGridB_CB;
    Kerker_weight = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_NumGridB_CB as size_t),
    ) as *mut ::core::ffi::c_double;
    N2D = CGlobals::Ngrid3 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid1;
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    'port_c_scope_10055: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::My_NumGridB_CB {
            'port_c_scope_14495: {
                GN = k + GNs;
                k3 = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid1);
                k2 = (GN - k3 * CGlobals::Ngrid2 * CGlobals::Ngrid1) / CGlobals::Ngrid1;
                if k2 < CGlobals::Ngrid2 / 2 as ::core::ffi::c_int {
                    sk2 = k2 as ::core::ffi::c_double;
                } else {
                    sk2 = (k2 - CGlobals::Ngrid2) as ::core::ffi::c_double;
                }
                if k3 < CGlobals::Ngrid3 / 2 as ::core::ffi::c_int {
                    sk3 = k3 as ::core::ffi::c_double;
                } else {
                    sk3 = (k3 - CGlobals::Ngrid3) as ::core::ffi::c_double;
                }
                Gx = sk2
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                Gy = sk2
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                Gz = sk2
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + sk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                G2 = Gx * Gx + Gy * Gy + Gz * Gz;
                'port_c_scope_14505: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_14509: {
                            if k2 == 0 as ::core::ffi::c_int && k3 == 0 as ::core::ffi::c_int {
                                'port_c_scope_14551: {
                                    sumL = 0.0f64;
                                    sumR = 0.0f64;
                                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_14581: {
                                            'port_c_scope_14691: {
                                                n1 = 0 as ::core::ffi::c_int;
                                                while n1 < k1 {
                                                    'port_c_scope_14731: {
                                                        sumL += 2.0f64
                                                            * *(*(*ReRhok.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((k + n1) as isize);
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                            'port_c_scope_14692: {
                                                n1 = k1 + 1 as ::core::ffi::c_int;
                                                while n1 < CGlobals::Ngrid1 {
                                                    'port_c_scope_14696: {
                                                        sumR += 2.0f64
                                                            * *(*(*ReRhok.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((k + n1) as isize);
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                        }
                                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_14584: {
                                            'port_c_scope_14585: {
                                                n1 = 0 as ::core::ffi::c_int;
                                                while n1 < k1 {
                                                    'port_c_scope_14640: {
                                                        sumL += *(*(*ReRhok.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                        .offset((k + n1) as isize)
                                                            + *(*(*ReRhok.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((k + n1) as isize);
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                            'port_c_scope_14586: {
                                                n1 = k1 + 1 as ::core::ffi::c_int;
                                                while n1 < CGlobals::Ngrid1 {
                                                    'port_c_scope_14590: {
                                                        sumR += *(*(*ReRhok.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                        .offset((k + n1) as isize)
                                                            + *(*(*ReRhok.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((k + n1) as isize);
                                                    }
                                                    n1 += 1;
                                                }
                                            }
                                        }
                                    }
                                    Q = 4.0f64 * fabs(sumL - sumR) * CGlobals::GridVol + 1.0f64;
                                }
                            } else {
                                'port_c_scope_14552: {
                                    Q = 1.0f64;
                                }
                            }
                            weight = (G2 + G02) / (G2 + G02p) * Q;
                            *Kerker_weight.offset((k + k1) as isize) = sqrt(weight);
                        }
                        k1 += 1;
                    }
                }
            }
            k += CGlobals::Ngrid1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_14475: {
            dtime(&raw mut Etime1);
            time1 = Etime1 - Stime1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_10428: {
            if firsttime != 0 {
                'port_c_scope_14401: {
                    PrintMemory(
                        b"DIIS_Mixing_Rhok: Re_OptRhok\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(size_Re_OptRhok as usize)
                            as ::core::ffi::c_long,
                        NULL.cast(),
                    );
                    PrintMemory(
                        b"DIIS_Mixing_Rhok: Im_OptRhok\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(size_Re_OptRhok as usize)
                            as ::core::ffi::c_long,
                        NULL.cast(),
                    );
                    PrintMemory(
                        b"DIIS_Mixing_Rhok: Kerker_weight\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(size_Kerker_weight as usize)
                            as ::core::ffi::c_long,
                        NULL.cast(),
                    );
                    firsttime = 0 as ::core::ffi::c_int;
                }
            }
            Kerker_Mixing_Rhok(
                0 as ::core::ffi::c_int,
                1.0f64,
                ReRhok,
                ImRhok,
                Residual_ReRhok,
                Residual_ImRhok,
                ReVk,
                ImVk,
                ReRhoAtomk,
                ImRhoAtomk,
            );
        }
    } else if SCF_iter == 2 as ::core::ffi::c_int {
        'port_c_scope_10431: {
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_14115: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_14241: {
                        'port_c_scope_14242: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::My_NumGridB_CB {
                                'port_c_scope_14246: {
                                    *(*Residual_ReRhok.offset(spin as isize)).offset(
                                        (2 as ::core::ffi::c_int * CGlobals::My_NumGridB_CB + k)
                                            as isize,
                                    ) = (*(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize)
                                        - *(*(*ReRhok.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize))
                                        * *Kerker_weight.offset(k as isize);
                                    *(*Residual_ImRhok.offset(spin as isize)).offset(
                                        (2 as ::core::ffi::c_int * CGlobals::My_NumGridB_CB + k)
                                            as isize,
                                    ) = (*(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize)
                                        - *(*(*ImRhok.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize))
                                        * *Kerker_weight.offset(k as isize);
                                }
                                k += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_14221: {
                    dtime(&raw mut Etime1);
                    time2 = Etime1 - Stime1;
                }
            }
            'port_c_scope_14117: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_14144: {
                        'port_c_scope_14145: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::My_NumGridB_CB {
                                'port_c_scope_14149: {
                                    *(*(*ReRhok.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize) = *(*(*ReRhok
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(spin as isize))
                                    .offset(k as isize);
                                    *(*(*ImRhok.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(spin as isize))
                                    .offset(k as isize) = *(*(*ImRhok
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(spin as isize))
                                    .offset(k as isize);
                                }
                                k += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            Kerker_Mixing_Rhok(
                0 as ::core::ffi::c_int,
                CGlobals::Mixing_weight,
                ReRhok,
                ImRhok,
                Residual_ReRhok,
                Residual_ImRhok,
                ReVk,
                ImVk,
                ReRhoAtomk,
                ImRhoAtomk,
            );
        }
    } else {
        'port_c_scope_10432: {
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_10434: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_13985: {
                        'port_c_scope_13986: {
                            k = 0 as ::core::ffi::c_int;
                            while k < CGlobals::My_NumGridB_CB {
                                'port_c_scope_13990: {
                                    *(*Residual_ReRhok.offset(spin as isize))
                                        .offset((CGlobals::My_NumGridB_CB + k) as isize) =
                                        (*(*(*ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize)
                                            - *(*(*ReRhok
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize))
                                            * *Kerker_weight.offset(k as isize);
                                    *(*Residual_ImRhok.offset(spin as isize))
                                        .offset((CGlobals::My_NumGridB_CB + k) as isize) =
                                        (*(*(*ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                        .offset(k as isize)
                                            - *(*(*ImRhok
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize))
                                            * *Kerker_weight.offset(k as isize);
                                }
                                k += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_13965: {
                    dtime(&raw mut Etime1);
                    time3 = Etime1 - Stime1;
                }
            }
            if (SCF_iter - 1 as ::core::ffi::c_int) < CGlobals::Num_Mixing_pDM {
                'port_c_scope_13930: {
                    NumMix = SCF_iter - 1 as ::core::ffi::c_int;
                    NumSlide = NumMix + 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_13931: {
                    NumMix = CGlobals::Num_Mixing_pDM;
                    NumSlide = NumMix;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_10438: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                    * CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                {
                    *My_NMat.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            'port_c_scope_10439: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_13753: {
                        M = NumMix + 1 as ::core::ffi::c_int;
                        N = NumMix + 1 as ::core::ffi::c_int;
                        K = CGlobals::My_NumGridB_CB;
                        alpha = 1.0f64;
                        beta = 1.0f64;
                        dgemm_(
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut M,
                            &raw mut N,
                            &raw mut K,
                            &raw mut alpha,
                            *Residual_ReRhok.offset(spin as isize),
                            &raw mut K,
                            *Residual_ReRhok.offset(spin as isize),
                            &raw mut K,
                            &raw mut beta,
                            My_NMat,
                            &raw mut M,
                        );
                        dgemm_(
                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut M,
                            &raw mut N,
                            &raw mut K,
                            &raw mut alpha,
                            *Residual_ImRhok.offset(spin as isize),
                            &raw mut K,
                            *Residual_ImRhok.offset(spin as isize),
                            &raw mut K,
                            &raw mut beta,
                            My_NMat,
                            &raw mut M,
                        );
                    }
                    spin += 1;
                }
            }
            MPI_Allreduce(
                My_NMat as *const ::core::ffi::c_void,
                NMat as *mut ::core::ffi::c_void,
                (NumMix + 1 as ::core::ffi::c_int) * (NumMix + 1 as ::core::ffi::c_int),
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            'port_c_scope_10441: {
                i = 0 as ::core::ffi::c_int;
                while i < NumMix {
                    'port_c_scope_13653: {
                        'port_c_scope_13654: {
                            j = 0 as ::core::ffi::c_int;
                            while j < NumMix {
                                'port_c_scope_13658: {
                                    *(*A.offset(i as isize)).offset(j as isize) = *NMat.offset(
                                        ((i + 1 as ::core::ffi::c_int)
                                            * (NumMix + 1 as ::core::ffi::c_int)
                                            + (j + 1 as ::core::ffi::c_int))
                                            as isize,
                                    );
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                'port_c_scope_13633: {
                    dtime(&raw mut Etime1);
                    time4 = Etime1 - Stime1;
                }
            }
            'port_c_scope_10443: {
                i = 4 as ::core::ffi::c_int;
                while 1 as ::core::ffi::c_int <= i {
                    'port_c_scope_13594: {
                        CGlobals::NormRD[i as usize] =
                            CGlobals::NormRD[(i - 1 as ::core::ffi::c_int) as usize];
                        CGlobals::History_Uele[i as usize] =
                            CGlobals::History_Uele[(i - 1 as ::core::ffi::c_int) as usize];
                    }
                    i -= 1;
                }
            }
            CGlobals::NormRD[0 as ::core::ffi::c_int as usize] = *(*A
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
            CGlobals::History_Uele[0 as ::core::ffi::c_int as usize] = CGlobals::Uele;
            'port_c_scope_10446: {
                SCFi = 1 as ::core::ffi::c_int;
                while SCFi <= NumMix {
                    'port_c_scope_13532: {
                        *(*A.offset((SCFi - 1 as ::core::ffi::c_int) as isize))
                            .offset(NumMix as isize) = -1.0f64;
                        *(*A.offset(NumMix as isize))
                            .offset((SCFi - 1 as ::core::ffi::c_int) as isize) = -1.0f64;
                    }
                    SCFi += 1;
                }
            }
            *(*A.offset(NumMix as isize)).offset(NumMix as isize) = 0.0f64;
            Inverse(NumMix, A, IA);
            'port_c_scope_10449: {
                SCFi = 1 as ::core::ffi::c_int;
                while SCFi <= NumMix {
                    'port_c_scope_12119: {
                        *alden.offset(SCFi as isize) = -*(*IA
                            .offset((SCFi - 1 as ::core::ffi::c_int) as isize))
                        .offset(NumMix as isize);
                    }
                    SCFi += 1;
                }
            }
            flag_nan = 0 as ::core::ffi::c_int;
            'port_c_scope_10451: {
                SCFi = 1 as ::core::ffi::c_int;
                while SCFi <= NumMix {
                    'port_c_scope_12023: {
                        sprintf(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                            *alden.offset(SCFi as isize),
                        );
                        if strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"nan\0" as *const u8 as *const ::core::ffi::c_char,
                        ) != NULL.cast()
                            || strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                            ) != NULL.cast()
                            || strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                            ) != NULL.cast()
                            || strstr(
                                &raw mut nanchar as *mut ::core::ffi::c_char,
                                b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
                            ) != NULL.cast()
                        {
                            'port_c_scope_12027: {
                                flag_nan = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    SCFi += 1;
                }
            }
            if flag_nan == 1 as ::core::ffi::c_int {
                'port_c_scope_11979: {
                    'port_c_scope_11980: {
                        SCFi = 1 as ::core::ffi::c_int;
                        while SCFi <= NumMix {
                            'port_c_scope_11998: {
                                *alden.offset(SCFi as isize) = 0.0f64;
                            }
                            SCFi += 1;
                        }
                    }
                    *alden.offset(1 as ::core::ffi::c_int as isize) = 0.1f64;
                    *alden.offset(2 as ::core::ffi::c_int as isize) = 0.9f64;
                }
            }
            if measure_time == 1 as ::core::ffi::c_int {
                dtime(&raw mut Stime1);
            }
            'port_c_scope_10454: {
                pSCF_iter = 1 as ::core::ffi::c_int;
                while pSCF_iter <= NumMix {
                    'port_c_scope_11863: {
                        tmp0 = *alden.offset(pSCF_iter as isize);
                        p0 = pSCF_iter * CGlobals::My_NumGridB_CB;
                        'port_c_scope_11866: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinmax {
                                'port_c_scope_11870: {
                                    'port_c_scope_11871: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::My_NumGridB_CB {
                                            'port_c_scope_11875: {
                                                *(*Re_OptRhok.offset(spin as isize))
                                                    .offset(k as isize) += tmp0
                                                    * *(*Residual_ReRhok.offset(spin as isize))
                                                        .offset((p0 + k) as isize);
                                                *(*Im_OptRhok.offset(spin as isize))
                                                    .offset(k as isize) += tmp0
                                                    * *(*Residual_ImRhok.offset(spin as isize))
                                                        .offset((p0 + k) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                    pSCF_iter += 1;
                }
            }
            if 1.0e-2f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize] {
                coef_OptRho = 0.5f64;
            } else if 1.0e-4f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-2f64
            {
                coef_OptRho = 0.6f64;
            } else if 1.0e-6f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-4f64
            {
                coef_OptRho = 0.7f64;
            } else if 1.0e-8f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-6f64
            {
                coef_OptRho = 0.8f64;
            } else if 1.0e-10f64 <= CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-8f64
            {
                coef_OptRho = 0.9f64;
            } else {
                coef_OptRho = 1.0f64;
            }
            if SCF_iter % CGlobals::EveryPulay_SCF == 0 as ::core::ffi::c_int {
                'port_c_scope_10686: {
                    CGlobals::Mixing_weight = 0.1f64 * CGlobals::Max_Mixing_weight;
                    if CGlobals::Mixing_weight < CGlobals::Min_Mixing_weight {
                        CGlobals::Mixing_weight = CGlobals::Min_Mixing_weight;
                    }
                    'port_c_scope_11296: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_11691: {
                                'port_c_scope_11692: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::My_NumGridB_CB {
                                        'port_c_scope_11696: {
                                            *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = 0.0f64;
                                            *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = 0.0f64;
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    'port_c_scope_11297: {
                        pSCF_iter = 1 as ::core::ffi::c_int;
                        while pSCF_iter <= NumMix {
                            'port_c_scope_11581: {
                                tmp0 = *alden.offset(pSCF_iter as isize);
                                'port_c_scope_11583: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_11587: {
                                            'port_c_scope_11588: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < CGlobals::My_NumGridB_CB {
                                                    'port_c_scope_11592: {
                                                        *(*(*ReRhok.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(spin as isize))
                                                        .offset(k as isize) += tmp0
                                                            * *(*(*ReRhok
                                                                .offset(pSCF_iter as isize))
                                                            .offset(spin as isize))
                                                            .offset(k as isize);
                                                        *(*(*ImRhok.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(spin as isize))
                                                        .offset(k as isize) += tmp0
                                                            * *(*(*ImRhok
                                                                .offset(pSCF_iter as isize))
                                                            .offset(spin as isize))
                                                            .offset(k as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            pSCF_iter += 1;
                        }
                    }
                    'port_c_scope_11298: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_11328: {
                                'port_c_scope_11329: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::My_NumGridB_CB {
                                        'port_c_scope_11333: {
                                            weight = 1.0f64
                                                / (*Kerker_weight.offset(k as isize)
                                                    * *Kerker_weight.offset(k as isize));
                                            *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) += coef_OptRho
                                                * *(*Re_OptRhok.offset(spin as isize))
                                                    .offset(k as isize)
                                                * weight;
                                            *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) += coef_OptRho
                                                * *(*Im_OptRhok.offset(spin as isize))
                                                    .offset(k as isize)
                                                * weight;
                                            tmp0 = *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize)
                                                - *(*(*ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                            tmp1 = *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize)
                                                - *(*(*ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                            if maxima_step < fabs(tmp0) + fabs(tmp1) {
                                                'port_c_scope_11341: {
                                                    *(*(*ReRhok.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(spin as isize))
                                                    .offset(k as isize) = sgn(tmp0) * maxima_step
                                                        + *(*(*ReRhok.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(spin as isize))
                                                        .offset(k as isize);
                                                    *(*(*ImRhok.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(spin as isize))
                                                    .offset(k as isize) = sgn(tmp1) * maxima_step
                                                        + *(*(*ImRhok.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(spin as isize))
                                                        .offset(k as isize);
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    if measure_time == 1 as ::core::ffi::c_int {
                        'port_c_scope_11301: {
                            dtime(&raw mut Etime1);
                            time5 = Etime1 - Stime1;
                        }
                    }
                }
            } else {
                'port_c_scope_10687: {
                    Min_Weight = CGlobals::Min_Mixing_weight;
                    Max_Weight = CGlobals::Max_Mixing_weight;
                    if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        == sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_10854: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        - CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_11185: {
                                    if Min_Weight < tmp0 {
                                        'port_c_scope_11197: {
                                            CGlobals::Mixing_weight = tmp0;
                                        }
                                    } else {
                                        'port_c_scope_11198: {
                                            CGlobals::Mixing_weight = Min_Weight;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_11186: {
                                    CGlobals::Mixing_weight = Max_Weight;
                                    CGlobals::SCF_RENZOKU += 1;
                                }
                            }
                        }
                    } else if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        == sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_10857: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        + CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_11087: {
                                    if Min_Weight < tmp0 {
                                        CGlobals::Mixing_weight = tmp0;
                                    } else {
                                        CGlobals::Mixing_weight = Min_Weight;
                                    }
                                }
                            } else {
                                CGlobals::Mixing_weight = Max_Weight;
                            }
                            CGlobals::SCF_RENZOKU = -(1 as ::core::ffi::c_int);
                        }
                    } else if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        != sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_10860: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        - CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_10980: {
                                    if Min_Weight < tmp0 {
                                        CGlobals::Mixing_weight = tmp0;
                                    } else {
                                        CGlobals::Mixing_weight = Min_Weight;
                                    }
                                }
                            } else {
                                'port_c_scope_10981: {
                                    CGlobals::Mixing_weight = Max_Weight;
                                    CGlobals::SCF_RENZOKU += 1;
                                }
                            }
                        }
                    } else if sgn(CGlobals::History_Uele[0 as ::core::ffi::c_int as usize]
                        - CGlobals::History_Uele[1 as ::core::ffi::c_int as usize])
                        as ::core::ffi::c_int
                        != sgn(CGlobals::History_Uele[1 as ::core::ffi::c_int as usize]
                            - CGlobals::History_Uele[2 as ::core::ffi::c_int as usize])
                            as ::core::ffi::c_int
                        && CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                            < CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_10863: {
                            tmp0 = CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                / largest(
                                    CGlobals::NormRD[1 as ::core::ffi::c_int as usize]
                                        + CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
                                    10e-10f64,
                                )
                                * CGlobals::Mixing_weight;
                            if tmp0 < Max_Weight {
                                'port_c_scope_10872: {
                                    if Min_Weight < tmp0 {
                                        CGlobals::Mixing_weight = tmp0;
                                    } else {
                                        CGlobals::Mixing_weight = Min_Weight;
                                    }
                                }
                            } else {
                                CGlobals::Mixing_weight = Max_Weight;
                            }
                            CGlobals::SCF_RENZOKU = -(1 as ::core::ffi::c_int);
                        }
                    }
                    Mix_wgt = CGlobals::Mixing_weight;
                    'port_c_scope_10692: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_10696: {
                                'port_c_scope_10697: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::My_NumGridB_CB {
                                        'port_c_scope_10701: {
                                            weight = 1.0f64
                                                / (*Kerker_weight.offset(k as isize)
                                                    * *Kerker_weight.offset(k as isize));
                                            wgt0 = Mix_wgt * weight;
                                            wgt1 = 1.0f64 - wgt0;
                                            *(*(*ReRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = wgt0
                                                * *(*(*ReRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize)
                                                + wgt1
                                                    * *(*(*ReRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(spin as isize))
                                                    .offset(k as isize);
                                            *(*(*ImRhok
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(k as isize) = wgt0
                                                * *(*(*ImRhok
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spin as isize))
                                                .offset(k as isize)
                                                + wgt1
                                                    * *(*(*ImRhok
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(spin as isize))
                                                    .offset(k as isize);
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
            }
            'port_c_scope_10457: {
                pSCF_iter = CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                    - 1 as ::core::ffi::c_int;
                while (0 as ::core::ffi::c_int) < pSCF_iter {
                    'port_c_scope_10582: {
                        'port_c_scope_10583: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinmax {
                                'port_c_scope_10587: {
                                    'port_c_scope_10588: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::My_NumGridB_CB {
                                            'port_c_scope_10592: {
                                                *(*(*ReRhok.offset(pSCF_iter as isize))
                                                    .offset(spin as isize))
                                                .offset(k as isize) = *(*(*ReRhok.offset(
                                                    (pSCF_iter - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                                *(*(*ImRhok.offset(pSCF_iter as isize))
                                                    .offset(spin as isize))
                                                .offset(k as isize) = *(*(*ImRhok.offset(
                                                    (pSCF_iter - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(spin as isize))
                                                .offset(k as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                    pSCF_iter -= 1;
                }
            }
            'port_c_scope_10458: {
                pSCF_iter = CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                    - 1 as ::core::ffi::c_int;
                while (0 as ::core::ffi::c_int) < pSCF_iter {
                    'port_c_scope_10462: {
                        p0 = pSCF_iter * CGlobals::My_NumGridB_CB;
                        p1 = (pSCF_iter - 1 as ::core::ffi::c_int) * CGlobals::My_NumGridB_CB;
                        'port_c_scope_10465: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinmax {
                                'port_c_scope_10469: {
                                    'port_c_scope_10470: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::My_NumGridB_CB {
                                            'port_c_scope_10474: {
                                                *(*Residual_ReRhok.offset(spin as isize))
                                                    .offset((p0 + k) as isize) =
                                                    *(*Residual_ReRhok.offset(spin as isize))
                                                        .offset((p1 + k) as isize);
                                                *(*Residual_ImRhok.offset(spin as isize))
                                                    .offset((p0 + k) as isize) =
                                                    *(*Residual_ImRhok.offset(spin as isize))
                                                        .offset((p1 + k) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                    pSCF_iter -= 1;
                }
            }
        }
    }
    'port_c_scope_10058: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_10303: {
                'port_c_scope_10304: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::My_NumGridB_CB {
                        'port_c_scope_10368: {
                            *ReVk.offset(k as isize) = *(*(*ReRhok
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(spin as isize))
                            .offset(k as isize);
                            *ImVk.offset(k as isize) = *(*(*ImRhok
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(spin as isize))
                            .offset(k as isize);
                        }
                        k += 1;
                    }
                }
                if spin == 0 as ::core::ffi::c_int || spin == 1 as ::core::ffi::c_int {
                    'port_c_scope_10307: {
                        Get_Value_inReal2D(
                            0 as ::core::ffi::c_int,
                            *CGlobals::Density_Grid_B.offset(spin as isize),
                            NULL.cast(),
                            ReVk,
                            ImVk,
                        );
                    }
                } else {
                    'port_c_scope_10308: {
                        Get_Value_inReal2D(
                            1 as ::core::ffi::c_int,
                            *CGlobals::Density_Grid_B.offset(2 as ::core::ffi::c_int as isize),
                            *CGlobals::Density_Grid_B.offset(3 as ::core::ffi::c_int as isize),
                            ReVk,
                            ImVk,
                        );
                    }
                }
            }
            spin += 1;
        }
    }
    Density_Grid_Copy_B2D(CGlobals::Density_Grid_B);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_10267: {
            printf(
                b"time1=%12.6f time2=%12.6f time3=%12.6f time4=%12.6f time5=%12.6f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                time1,
                time2,
                time3,
                time4,
                time5,
            );
        }
    }
    free(alden as *mut ::core::ffi::c_void);
    'port_c_scope_10062: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_10236: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    'port_c_scope_10064: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_10203: {
                free(*My_A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(My_A as *mut ::core::ffi::c_void);
    'port_c_scope_10066: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_10169: {
                free(*IA.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(IA as *mut ::core::ffi::c_void);
    free(My_NMat as *mut ::core::ffi::c_void);
    free(NMat as *mut ::core::ffi::c_void);
    'port_c_scope_10070: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_10125: {
                free(*Re_OptRhok.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Re_OptRhok as *mut ::core::ffi::c_void);
    'port_c_scope_10072: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinmax {
            'port_c_scope_10093: {
                free(*Im_OptRhok.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Im_OptRhok as *mut ::core::ffi::c_void);
    free(Kerker_weight as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Inverse(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut ia: *mut *mut ::core::ffi::c_double,
) {
    let mut method_flag: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if method_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_12168: {
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut k: ::core::ffi::c_int = 0;
            let mut w: ::core::ffi::c_double = 0.;
            let mut x: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut y: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut da: *mut *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
            x = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            y = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_12838: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13459: {
                        *x.offset(i as isize) = 0.0f64;
                        *y.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            da = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_12840: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13383: {
                        let fresh5 = &raw mut *da.offset(i as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_13385: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                                'port_c_scope_13389: {
                                    *(*da.offset(i as isize)).offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if n == -(1 as ::core::ffi::c_int) {
                'port_c_scope_12895: {
                    'port_c_scope_13332: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_13336: {
                                'port_c_scope_13337: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::List_YOUSO
                                        [38 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_13341: {
                                            *(*a.offset(i as isize)).offset(j as isize) = 0.0f64;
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
                'port_c_scope_12896: {
                    'port_c_scope_12897: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= n {
                            'port_c_scope_13289: {
                                'port_c_scope_13290: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= n {
                                        'port_c_scope_13294: {
                                            *(*da.offset(i as isize)).offset(j as isize) =
                                                *(*a.offset(i as isize)).offset(j as isize);
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_12898: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= n - 1 as ::core::ffi::c_int {
                            'port_c_scope_13160: {
                                w = 1.0f64 / *(*a.offset(k as isize)).offset(k as isize);
                                'port_c_scope_13162: {
                                    i = k + 1 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_13166: {
                                            *(*a.offset(i as isize)).offset(k as isize) =
                                                w * *(*a.offset(i as isize)).offset(k as isize);
                                            'port_c_scope_13168: {
                                                j = k + 1 as ::core::ffi::c_int;
                                                while j <= n {
                                                    'port_c_scope_13172: {
                                                        *(*a.offset(i as isize))
                                                            .offset(j as isize) = *(*a
                                                            .offset(i as isize))
                                                        .offset(j as isize)
                                                            - *(*a.offset(i as isize))
                                                                .offset(k as isize)
                                                                * *(*a.offset(k as isize))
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
                            k += 1;
                        }
                    }
                    'port_c_scope_12899: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= n {
                            'port_c_scope_12951: {
                                'port_c_scope_12952: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i <= n {
                                        'port_c_scope_13072: {
                                            if i == k {
                                                *y.offset(i as isize) = 1.0f64;
                                            } else {
                                                *y.offset(i as isize) = 0.0f64;
                                            }
                                            'port_c_scope_13074: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j <= i - 1 as ::core::ffi::c_int {
                                                    'port_c_scope_13078: {
                                                        *y.offset(i as isize) = *y
                                                            .offset(i as isize)
                                                            - *(*a.offset(i as isize))
                                                                .offset(j as isize)
                                                                * *y.offset(j as isize);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                'port_c_scope_12953: {
                                    i = n;
                                    while 0 as ::core::ffi::c_int <= i {
                                        'port_c_scope_12957: {
                                            *x.offset(i as isize) = *y.offset(i as isize);
                                            'port_c_scope_12959: {
                                                j = n;
                                                while i + 1 as ::core::ffi::c_int <= j {
                                                    'port_c_scope_13005: {
                                                        *x.offset(i as isize) = *x
                                                            .offset(i as isize)
                                                            - *(*a.offset(i as isize))
                                                                .offset(j as isize)
                                                                * *x.offset(j as isize);
                                                    }
                                                    j -= 1;
                                                }
                                            }
                                            *x.offset(i as isize) = *x.offset(i as isize)
                                                / *(*a.offset(i as isize)).offset(i as isize);
                                            *(*ia.offset(i as isize)).offset(k as isize) =
                                                *x.offset(i as isize);
                                        }
                                        i -= 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                    'port_c_scope_12900: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= n {
                            'port_c_scope_12904: {
                                'port_c_scope_12905: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= n {
                                        'port_c_scope_12909: {
                                            *(*a.offset(i as isize)).offset(j as isize) =
                                                *(*da.offset(i as isize)).offset(j as isize);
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
            'port_c_scope_12842: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                    'port_c_scope_12870: {
                        free(*da.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(da as *mut ::core::ffi::c_void);
            free(y as *mut ::core::ffi::c_void);
            free(x as *mut ::core::ffi::c_void);
        }
    } else if method_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_12171: {
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut M: ::core::ffi::c_int = 0;
            let mut N: ::core::ffi::c_int = 0;
            let mut LDA: ::core::ffi::c_int = 0;
            let mut INFO: ::core::ffi::c_int = 0;
            let mut IPIV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
            let mut LWORK: ::core::ffi::c_int = 0;
            let mut A: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut WORK: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            A = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            WORK = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            IPIV = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_12565: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_12732: {
                        'port_c_scope_12733: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_12737: {
                                    *A.offset((i * (n + 1 as ::core::ffi::c_int) + j) as isize) =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            M = n + 1 as ::core::ffi::c_int;
            N = M;
            LDA = M;
            LWORK = M;
            dgetrf_(
                &raw mut M,
                &raw mut N,
                A,
                &raw mut LDA,
                IPIV as *mut INTEGER,
                &raw mut INFO,
            );
            dgetri_(
                &raw mut N,
                A,
                &raw mut LDA,
                IPIV as *mut INTEGER,
                WORK,
                &raw mut LWORK,
                &raw mut INFO,
            );
            'port_c_scope_12572: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_12600: {
                        'port_c_scope_12601: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_12605: {
                                    *(*ia.offset(i as isize)).offset(j as isize) =
                                        *A.offset((i * (n + 1 as ::core::ffi::c_int) + j) as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            free(IPIV as *mut ::core::ffi::c_void);
            free(WORK as *mut ::core::ffi::c_void);
            free(A as *mut ::core::ffi::c_void);
        }
    } else if method_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_12174: {
            let mut N: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut k: ::core::ffi::c_int = 0;
            let mut A: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut B: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut ko: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut sum: ::core::ffi::c_double = 0.;
            N = n + 1 as ::core::ffi::c_int;
            A = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            B = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            ko = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_12182: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_12446: {
                        'port_c_scope_12447: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_12451: {
                                    *A.offset((j * N + i) as isize) =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            Eigen_lapack3(A, ko, N, N);
            'port_c_scope_12184: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_12397: {
                        *ko.offset(i as isize) = 1.0f64 / (*ko.offset(i as isize) + 1.0e-13f64);
                    }
                    i += 1;
                }
            }
            'port_c_scope_12185: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_12340: {
                        'port_c_scope_12341: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_12345: {
                                    *B.offset((i * N + j) as isize) =
                                        *A.offset((i * N + j) as isize) * *ko.offset(i as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_12186: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_12303: {
                        'port_c_scope_12304: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_12308: {
                                    *(*ia.offset(i as isize)).offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_12187: {
                i = 0 as ::core::ffi::c_int;
                while i < N {
                    'port_c_scope_12215: {
                        'port_c_scope_12216: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_12220: {
                                    sum = 0.0f64;
                                    'port_c_scope_12222: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < N {
                                            'port_c_scope_12242: {
                                                sum += *A.offset((k * N + i) as isize)
                                                    * *B.offset((k * N + j) as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                    *(*ia.offset(i as isize)).offset(j as isize) = sum;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            free(ko as *mut ::core::ffi::c_void);
            free(B as *mut ::core::ffi::c_void);
            free(A as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Inverse2(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut ia: *mut *mut ::core::ffi::c_double,
) {
    let mut N: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    N = n + 1 as ::core::ffi::c_int;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((N + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_26526: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_26802: {
                'port_c_scope_26803: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_26807: {
                            *A.offset((j * N + i) as isize) =
                                *(*a.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Eigen_lapack3(A, ko, N, N);
    'port_c_scope_26528: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_26741: {
                printf(
                    b"i=%2d ko=%18.15f iko=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    *ko.offset(i as isize),
                    1.0f64 / *ko.offset(i as isize),
                );
                *ko.offset(i as isize) = 1.0f64 / *ko.offset(i as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_26529: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_26684: {
                'port_c_scope_26685: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_26689: {
                            *B.offset((i * N + j) as isize) =
                                *A.offset((i * N + j) as isize) * *ko.offset(i as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_26530: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_26647: {
                'port_c_scope_26648: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_26652: {
                            *(*ia.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_26531: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_26559: {
                'port_c_scope_26560: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_26564: {
                            sum = 0.0f64;
                            'port_c_scope_26566: {
                                k = 0 as ::core::ffi::c_int;
                                while k < N {
                                    'port_c_scope_26586: {
                                        sum += *A.offset((k * N + i) as isize)
                                            * *B.offset((k * N + j) as isize);
                                    }
                                    k += 1;
                                }
                            }
                            *(*ia.offset(i as isize)).offset(j as isize) = sum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Complex_Inverse(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut ia: *mut *mut ::core::ffi::c_double,
    mut b: *mut *mut ::core::ffi::c_double,
    mut ib: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut w2: ::core::ffi::c_double = 0.;
    let mut re: ::core::ffi::c_double = 0.;
    let mut im: ::core::ffi::c_double = 0.;
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut x: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut y: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut da: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    x = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    y = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    da = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_25325: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_26436: {
                let fresh10 = &raw mut *da.offset(i as isize);
                *fresh10 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                )) as *mut dcomplex;
            }
            i += 1;
        }
    }
    if n == -(1 as ::core::ffi::c_int) {
        'port_c_scope_25380: {
            'port_c_scope_26373: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                    'port_c_scope_26377: {
                        'port_c_scope_26378: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                                'port_c_scope_26382: {
                                    *(*a.offset(i as isize)).offset(j as isize) = 0.0f64;
                                    *(*ia.offset(i as isize)).offset(j as isize) = 0.0f64;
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
        'port_c_scope_25381: {
            'port_c_scope_25382: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_26307: {
                        'port_c_scope_26308: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_26312: {
                                    (*(*da.offset(i as isize)).offset(j as isize)).r =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                    (*(*da.offset(i as isize)).offset(j as isize)).i =
                                        *(*ia.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_25383: {
                k = 0 as ::core::ffi::c_int;
                while k <= n - 1 as ::core::ffi::c_int {
                    'port_c_scope_25972: {
                        w.r = *(*a.offset(k as isize)).offset(k as isize);
                        w.i = *(*ia.offset(k as isize)).offset(k as isize);
                        w2 = 1.0f64 / (w.r * w.r + w.i * w.i);
                        'port_c_scope_25976: {
                            i = k + 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_25980: {
                                    re = w2
                                        * (w.r * *(*a.offset(i as isize)).offset(k as isize)
                                            + w.i * *(*ia.offset(i as isize)).offset(k as isize));
                                    im = w2
                                        * (w.r * *(*ia.offset(i as isize)).offset(k as isize)
                                            - w.i * *(*a.offset(i as isize)).offset(k as isize));
                                    *(*a.offset(i as isize)).offset(k as isize) = re;
                                    *(*ia.offset(i as isize)).offset(k as isize) = im;
                                    'port_c_scope_25985: {
                                        j = k + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_25989: {
                                                re = *(*a.offset(i as isize)).offset(j as isize)
                                                    - (*(*a.offset(i as isize)).offset(k as isize)
                                                        * *(*a.offset(k as isize))
                                                            .offset(j as isize)
                                                        - *(*ia.offset(i as isize))
                                                            .offset(k as isize)
                                                            * *(*ia.offset(k as isize))
                                                                .offset(j as isize));
                                                im = *(*ia.offset(i as isize)).offset(j as isize)
                                                    - (*(*a.offset(i as isize)).offset(k as isize)
                                                        * *(*ia.offset(k as isize))
                                                            .offset(j as isize)
                                                        + *(*ia.offset(i as isize))
                                                            .offset(k as isize)
                                                            * *(*a.offset(k as isize))
                                                                .offset(j as isize));
                                                *(*a.offset(i as isize)).offset(j as isize) = re;
                                                *(*ia.offset(i as isize)).offset(j as isize) = im;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_25384: {
                k = 0 as ::core::ffi::c_int;
                while k <= n {
                    'port_c_scope_25459: {
                        'port_c_scope_25460: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_25785: {
                                    if i == k {
                                        'port_c_scope_25911: {
                                            (*y.offset(i as isize)).r = 1.0f64;
                                            (*y.offset(i as isize)).i = 0.0f64;
                                        }
                                    } else {
                                        'port_c_scope_25912: {
                                            (*y.offset(i as isize)).r = 0.0f64;
                                            (*y.offset(i as isize)).i = 0.0f64;
                                        }
                                    }
                                    'port_c_scope_25787: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= i - 1 as ::core::ffi::c_int {
                                            'port_c_scope_25791: {
                                                (*y.offset(i as isize)).r = (*y.offset(i as isize))
                                                    .r
                                                    - (*(*a.offset(i as isize)).offset(j as isize)
                                                        * (*y.offset(j as isize)).r
                                                        - *(*ia.offset(i as isize))
                                                            .offset(j as isize)
                                                            * (*y.offset(j as isize)).i);
                                                (*y.offset(i as isize)).i = (*y.offset(i as isize))
                                                    .i
                                                    - (*(*a.offset(i as isize)).offset(j as isize)
                                                        * (*y.offset(j as isize)).i
                                                        + *(*ia.offset(i as isize))
                                                            .offset(j as isize)
                                                            * (*y.offset(j as isize)).r);
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_25461: {
                            i = n;
                            while 0 as ::core::ffi::c_int <= i {
                                'port_c_scope_25465: {
                                    *x.offset(i as isize) = *y.offset(i as isize);
                                    'port_c_scope_25467: {
                                        j = n;
                                        while i + 1 as ::core::ffi::c_int <= j {
                                            'port_c_scope_25641: {
                                                (*x.offset(i as isize)).r = (*x.offset(i as isize))
                                                    .r
                                                    - (*(*a.offset(i as isize)).offset(j as isize)
                                                        * (*x.offset(j as isize)).r
                                                        - *(*ia.offset(i as isize))
                                                            .offset(j as isize)
                                                            * (*x.offset(j as isize)).i);
                                                (*x.offset(i as isize)).i = (*x.offset(i as isize))
                                                    .i
                                                    - (*(*a.offset(i as isize)).offset(j as isize)
                                                        * (*x.offset(j as isize)).i
                                                        + *(*ia.offset(i as isize))
                                                            .offset(j as isize)
                                                            * (*x.offset(j as isize)).r);
                                            }
                                            j -= 1;
                                        }
                                    }
                                    w.r = *(*a.offset(i as isize)).offset(i as isize);
                                    w.i = *(*ia.offset(i as isize)).offset(i as isize);
                                    w2 = 1.0f64 / (w.r * w.r + w.i * w.i);
                                    re = w2
                                        * (w.r * (*x.offset(i as isize)).r
                                            + w.i * (*x.offset(i as isize)).i);
                                    im = w2
                                        * (w.r * (*x.offset(i as isize)).i
                                            - w.i * (*x.offset(i as isize)).r);
                                    (*x.offset(i as isize)).r = re;
                                    (*x.offset(i as isize)).i = im;
                                    *(*b.offset(i as isize)).offset(k as isize) =
                                        (*x.offset(i as isize)).r;
                                    *(*ib.offset(i as isize)).offset(k as isize) =
                                        (*x.offset(i as isize)).i;
                                }
                                i -= 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_25385: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_25389: {
                        'port_c_scope_25390: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_25394: {
                                    *(*a.offset(i as isize)).offset(j as isize) =
                                        (*(*da.offset(i as isize)).offset(j as isize)).r;
                                    *(*ia.offset(i as isize)).offset(j as isize) =
                                        (*(*da.offset(i as isize)).offset(j as isize)).i;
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
    free(x as *mut ::core::ffi::c_void);
    free(y as *mut ::core::ffi::c_void);
    'port_c_scope_25329: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
            'port_c_scope_25341: {
                free(*da.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(da as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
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
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut T: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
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
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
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
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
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
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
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
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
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
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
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
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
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
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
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
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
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
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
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
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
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
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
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
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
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
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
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
        pub(super) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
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
        pub(super) static mut np_rows: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_e: [::core::ffi::c_int; 2];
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
