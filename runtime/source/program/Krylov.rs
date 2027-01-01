// Original source: source/Krylov.c.
// /**********************************************************************
//   Krylov.c:
//
//      Krylov.c is a subroutine to perform a Krylov subspace
//      method developed by T.Ozaki.
//
//   Log of Krylov.c
//
//      10/June/2005  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
#[cfg(target_arch = "x86")]
pub use ::core::arch::x86::{
    __m128d, _mm_add_pd, _mm_loadu_pd, _mm_mul_pd, _mm_setzero_pd, _mm_storeu_pd,
};
#[cfg(target_arch = "x86_64")]
pub use ::core::arch::x86_64::{
    __m128d, _mm_add_pd, _mm_loadu_pd, _mm_mul_pd, _mm_setzero_pd, _mm_storeu_pd,
};
extern "C" {
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn Eigen_lapack(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn Eigen_lapack2(
        a: *mut ::core::ffi::c_double,
        csize: ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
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
    fn dsyevd_(
        JOBZ: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        IWORK: *mut INTEGER,
        LIWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dsyevr_(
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
        ISUPPZ: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        IWORK: *mut INTEGER,
        LIWORK: *mut INTEGER,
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
    fn dpotrf_(
        uplo: *mut ::core::ffi::c_char,
        n: *mut INTEGER,
        a: *mut ::core::ffi::c_double,
        lda: *mut INTEGER,
        info: *mut INTEGER,
    );
    fn dpotri_(
        uplo: *mut ::core::ffi::c_char,
        n: *mut INTEGER,
        a: *mut ::core::ffi::c_double,
        lda: *mut INTEGER,
        info: *mut INTEGER,
    );
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_get_num_procs() -> ::core::ffi::c_int;
}

pub use crate::openmx_common::{
    _IO_lock_t, __off64_t, __off_t, __uint16_t, __uint32_t, __uint64_t, size_t, _IO_FILE, FILE,
};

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

pub use crate::openmx_common::{
    _IO_codecvt, _IO_marker, _IO_wide_data, dcomplex, ompi_communicator_t, ompi_datatype_t,
    ompi_op_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_Struct, EXX_t, MPI_Comm,
    MPI_Datatype, MPI_Op, Type_DS_VNA, Type_Orbs_Grid, INTEGER,
};

pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const error_check: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const cutoff_value: ::core::ffi::c_double = Threshold_OLP_Eigen;
pub const MPI_INT: MPI_Datatype = (&raw mut Port_mpi::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut Port_mpi::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut Port_mpi::ompi_mpi_op_sum).cast();
#[no_mangle]
pub unsafe extern "C" fn Krylov(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut time0: ::core::ffi::c_double = 0.;
    if (CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10296: {
            if CGlobals::atomnum <= CGlobals::NUMPROCS_MPI_COMM_WORLD
                && (1 as ::core::ffi::c_int) < CGlobals::openmp_threads_num
            {
                time0 = Krylov_Col_trd(mode, SCF_iter, Hks, OLP0, CDM, EDM, Eele0, Eele1);
            } else {
                time0 = Krylov_Col(mode, SCF_iter, Hks, OLP0, CDM, EDM, Eele0, Eele1);
            }
        }
    } else if (CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_10299: {
            printf(
                b"Spin-orbit coupling is not supported for collinear DFT calculations.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10302: {
            printf(
                b"The O(N) Krylov subspace method is not supported for non-collinear DFT calculations.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    }
    return time0;
}
unsafe extern "C" fn Krylov_Col(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    static mut recalc_firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    static mut recalc_flag: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut is: ::core::ffi::c_int = 0;
    let mut js: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut NUM0: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut NUM1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Rn2: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut max_size1: ::core::ffi::c_int = 0;
    let mut max_size2: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut P_min: ::core::ffi::c_int = 0;
    let mut m_size: ::core::ffi::c_int = 0;
    let mut q1: ::core::ffi::c_int = 0;
    let mut q2: ::core::ffi::c_int = 0;
    let mut csize: ::core::ffi::c_int = 0;
    let mut Residues_size: ::core::ffi::c_int = 0;
    let mut h_AN1: ::core::ffi::c_int = 0;
    let mut Mh_AN1: ::core::ffi::c_int = 0;
    let mut h_AN2: ::core::ffi::c_int = 0;
    let mut Gh_AN1: ::core::ffi::c_int = 0;
    let mut Gh_AN2: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut rl1: ::core::ffi::c_int = 0;
    let mut rl2: ::core::ffi::c_int = 0;
    let mut rl: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut ct_on: ::core::ffi::c_int = 0;
    let mut Msize2_max: ::core::ffi::c_int = 0;
    static mut TZ: ::core::ffi::c_double = 0.;
    let mut My_TZ: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut srt: ::core::ffi::c_double = 0.;
    let mut sum00: ::core::ffi::c_double = 0.;
    let mut sum10: ::core::ffi::c_double = 0.;
    let mut sum20: ::core::ffi::c_double = 0.;
    let mut sum30: ::core::ffi::c_double = 0.;
    let mut sum01: ::core::ffi::c_double = 0.;
    let mut sum11: ::core::ffi::c_double = 0.;
    let mut sum21: ::core::ffi::c_double = 0.;
    let mut sum31: ::core::ffi::c_double = 0.;
    let mut sum02: ::core::ffi::c_double = 0.;
    let mut sum12: ::core::ffi::c_double = 0.;
    let mut sum22: ::core::ffi::c_double = 0.;
    let mut sum32: ::core::ffi::c_double = 0.;
    let mut sum03: ::core::ffi::c_double = 0.;
    let mut sum13: ::core::ffi::c_double = 0.;
    let mut sum23: ::core::ffi::c_double = 0.;
    let mut sum33: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut b2: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut Sx: ::core::ffi::c_double = 0.;
    let mut Dx: ::core::ffi::c_double = 0.;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut emin: ::core::ffi::c_double = 0.;
    let mut emax: ::core::ffi::c_double = 0.;
    let mut de: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut Stime2: ::core::ffi::c_double = 0.;
    let mut Etime2: ::core::ffi::c_double = 0.;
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
    let mut Erange: ::core::ffi::c_double = 0.;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut max_x: ::core::ffi::c_double = 30.0f64;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut spetrum_radius: ::core::ffi::c_double = 0.;
    let mut EVal: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Residues: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut PDOS_DC: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize4: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize5: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut LO_TC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut HO_TC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_47467: {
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
        }
    }
    Msize = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize4 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize2_max = 0 as ::core::ffi::c_int;
    'port_c_scope_10450: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_47313: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_47316: {
                        *Msize.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_47317: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        NUM = 0 as ::core::ffi::c_int;
                        'port_c_scope_47320: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_47333: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    NUM += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                        *Msize.offset(Mc_AN as isize) = NUM;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_10451: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_47185: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_47209: {
                        *Msize2.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_47210: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        NUM = 0 as ::core::ffi::c_int;
                        'port_c_scope_47213: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_47227: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    NUM += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                        *Msize2.offset(Mc_AN as isize) = NUM;
                    }
                }
                if Msize2_max < *Msize2.offset(Mc_AN as isize) {
                    Msize2_max = *Msize2.offset(Mc_AN as isize) + 4 as ::core::ffi::c_int;
                }
            }
            Mc_AN += 1;
        }
    }
    *Msize3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    *Msize4.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    'port_c_scope_10454: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_47093: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                ct_on = *CGlobals::Spe_Total_CNO.offset(wan as isize);
                *Msize3.offset(Mc_AN as isize) = *CGlobals::rlmax_EC.offset(Mc_AN as isize)
                    * *CGlobals::EKC_core_size.offset(Mc_AN as isize);
                *Msize4.offset(Mc_AN as isize) = *CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                    * *CGlobals::EKC_core_size.offset(Mc_AN as isize);
            }
            Mc_AN += 1;
        }
    }
    m_size = 0 as ::core::ffi::c_int;
    EVal = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10457: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_46996: {
                let fresh0 = &raw mut *EVal.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_46998: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_47002: {
                            n2 = *Msize3.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int;
                            m_size += n2;
                            let fresh1 =
                                &raw mut *(*EVal.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_46974: {
            PrintMemory(
                b"Krylov: EVal\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_46933: {
            'port_c_scope_46934: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_46938: {
                        printf(
                            b"<Krylov> myid=%4d Mc_AN=%4d Gc_AN=%4d Msize=%4d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid,
                            Mc_AN,
                            *CGlobals::M2G.offset(Mc_AN as isize),
                            *Msize.offset(Mc_AN as isize),
                        );
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    m_size = 0 as ::core::ffi::c_int;
    PDOS_DC = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10462: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_46838: {
                let fresh2 = &raw mut *PDOS_DC.offset(spin as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_46840: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_46844: {
                            n2 = *Msize3.offset(Mc_AN as isize) + 4 as ::core::ffi::c_int;
                            m_size += n2;
                            let fresh3 =
                                &raw mut *(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_46815: {
            PrintMemory(
                b"Krylov: PDOS_DC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    }
    LO_TC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_10465: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_46769: {
                let fresh4 = &raw mut *LO_TC.offset(spin as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            spin += 1;
        }
    }
    HO_TC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_10467: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_46721: {
                let fresh5 = &raw mut *HO_TC.offset(spin as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            spin += 1;
        }
    }
    Residues = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10469: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_46463: {
                let fresh6 = &raw mut *Residues.offset(spin as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_46465: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_46469: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_46623: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_46624: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                            }
                            let fresh7 =
                                &raw mut *(*Residues.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh7 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_46472: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_46476: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_46544: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_46545: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        let fresh8 = &raw mut *(*(*Residues.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh8 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(tno1 as size_t),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_46479: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_46483: {
                                                    let fresh9 = &raw mut *(*(*(*Residues
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh9 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno2 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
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
    'port_c_scope_10470: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_46424: {
                let fresh10 = &raw mut *(*(*(*(*Residues.offset(spin as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    'port_c_scope_10471: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_46250: {
                'port_c_scope_46251: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_46255: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_46259: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_46263: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_46267: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_46271: {
                                                    'port_c_scope_46272: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_46276: {
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = 0.0f64;
                                                                *(*(*(*(*EDM
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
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
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_45881: {
            'port_c_scope_45882: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_45886: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_45891: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_45997: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_46008: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_46044: {
                                                    'port_c_scope_46045: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                            + *CGlobals::S_Snd_Num
                                                                .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_46049: {
                                                                Mc_AN = *(*CGlobals::Snd_MAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Gc_AN = *(*CGlobals::Snd_GAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_46054: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_46058: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            size1 += tno1 * tno2;
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                        *CGlobals::Snd_HFS_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_45998: {
                                        *CGlobals::Snd_HFS_Size.offset(IDS as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_45938: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *CGlobals::Rcv_HFS_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_45939: {
                                        *CGlobals::Rcv_HFS_Size.offset(IDR as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        } else {
                            'port_c_scope_45892: {
                                *CGlobals::Snd_HFS_Size.offset(IDS as isize) =
                                    0 as ::core::ffi::c_int;
                                *CGlobals::Rcv_HFS_Size.offset(IDR as isize) =
                                    0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    max_size1 = 0 as ::core::ffi::c_int;
    max_size2 = 0 as ::core::ffi::c_int;
    'port_c_scope_10476: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_45825: {
                size1 = *CGlobals::Snd_HFS_Size.offset(ID as isize);
                if max_size1 < size1 {
                    max_size1 = size1;
                }
                size2 = *CGlobals::Rcv_HFS_Size.offset(ID as isize);
                if max_size2 < size2 {
                    max_size2 = size2;
                }
            }
            ID += 1;
        }
    }
    tmp_array = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(max_size1 as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_array2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(max_size2 as size_t),
    ) as *mut ::core::ffi::c_double;
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10480: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_45234: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_45239: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_45515: {
                                size1 = *CGlobals::Snd_HFS_Size.offset(IDS as isize);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_45518: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_45549: {
                                            'port_c_scope_45550: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_45554: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_45559: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_45563: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_45567: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_45571: {
                                                                                'port_c_scope_45572: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_45576: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*Hks
                                                                                                .offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    MPI_DOUBLE,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_45269: {
                                size2 = *CGlobals::Rcv_HFS_Size.offset(IDR as isize);
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    MPI_DOUBLE,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_45273: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_45277: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_45279: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_45283: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_45288: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_45292: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_45296: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_45300: {
                                                                                'port_c_scope_45301: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_45305: {
                                                                                            *(*(*(*(*Hks.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_45244: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_44653: {
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_44655: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_44659: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_44664: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_44949: {
                                        size1 = *CGlobals::Snd_HFS_Size.offset(IDS as isize)
                                            / (1 as ::core::ffi::c_int + CGlobals::SpinP_switch);
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_44952: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_44985: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_44990: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_44994: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_44998: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_45002: {
                                                                            'port_c_scope_45003: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_45007: {
                                                                                        *tmp_array.offset(num as isize) = *(*(*(*OLP0
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                        MPI_Isend(
                                            tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size1,
                                            MPI_DOUBLE,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_44700: {
                                        size2 = *CGlobals::Rcv_HFS_Size.offset(IDR as isize)
                                            / (1 as ::core::ffi::c_int + CGlobals::SpinP_switch);
                                        MPI_Recv(
                                            tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size2,
                                            MPI_DOUBLE,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_44705: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                            {
                                                'port_c_scope_44709: {
                                                    Mc_AN += 1;
                                                    Gc_AN = *(*CGlobals::Rcv_GAN
                                                        .offset(IDR as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_44714: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_44718: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_44722: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_44726: {
                                                                            'port_c_scope_44727: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_44731: {
                                                                                        *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_44669: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    free(tmp_array as *mut ::core::ffi::c_void);
    free(tmp_array2 as *mut ::core::ffi::c_void);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_44621: {
            dtime(&raw mut Etime1);
            time1 = Etime1 - Stime1;
        }
    }
    if sqrt(fabs(CGlobals::NormRD[0 as ::core::ffi::c_int as usize]))
        < 0.2f64 + 0.10f64 * CGlobals::atomnum as ::core::ffi::c_double
        && recalc_firsttime != 0
    {
        'port_c_scope_44584: {
            recalc_flag = 1 as ::core::ffi::c_int;
            recalc_firsttime = 0 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_44585: {
            recalc_flag = 0 as ::core::ffi::c_int;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        recalc_firsttime = 1 as ::core::ffi::c_int;
    }
    if error_check == 1 as ::core::ffi::c_int {
        'port_c_scope_44559: {
            printf(
                b"SCF_iter=%2d recalc_firsttime=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                SCF_iter,
                recalc_firsttime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime2);
    }
    {
        // Original shared locals written by C773: same-name raw views of their storage.
        let time2 = &raw mut time2;
        let time3 = &raw mut time3;
        let time4 = &raw mut time4;
        let time5 = &raw mut time5;
        let time6 = &raw mut time6;
        let time7 = &raw mut time7;
        let time8 = &raw mut time8;
        let time9 = &raw mut time9;
        let time10 = &raw mut time10;
        let time11 = &raw mut time11;
        crate::port_openmp::parallel(&|| {
            // Original C773 private bindings; the join precedes the original continuation.

            'port_c_scope_10489: {
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut wan: ::core::ffi::c_int = 0;
                let mut spin: ::core::ffi::c_int = 0;
                let mut ig: ::core::ffi::c_int = 0;
                let mut ian: ::core::ffi::c_int = 0;
                let mut ih: ::core::ffi::c_int = 0;
                let mut kl: ::core::ffi::c_int = 0;
                let mut jg: ::core::ffi::c_int = 0;
                let mut jan: ::core::ffi::c_int = 0;
                let mut Bnum: ::core::ffi::c_int = 0;
                let mut m: ::core::ffi::c_int = 0;
                let mut n: ::core::ffi::c_int = 0;
                let mut rl: ::core::ffi::c_int = 0;
                let mut Anum: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut k: ::core::ffi::c_int = 0;
                let mut Gi: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut NUM: ::core::ffi::c_int = 0;
                let mut n2: ::core::ffi::c_int = 0;
                let mut csize: ::core::ffi::c_int = 0;
                let mut is: ::core::ffi::c_int = 0;
                let mut i2: ::core::ffi::c_int = 0;
                let mut i1: ::core::ffi::c_int = 0;
                let mut rl1: ::core::ffi::c_int = 0;
                let mut js: ::core::ffi::c_int = 0;
                let mut ip: ::core::ffi::c_int = 0;
                let mut po1: ::core::ffi::c_int = 0;
                let mut tno1: ::core::ffi::c_int = 0;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tno2: ::core::ffi::c_int = 0;
                let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
                let mut KU_d1: ::core::ffi::c_int = 0;
                let mut KU_d2: ::core::ffi::c_int = 0;
                let mut lda: ::core::ffi::c_int = 0;
                let mut ldb: ::core::ffi::c_int = 0;
                let mut ldc: ::core::ffi::c_int = 0;
                let mut M: ::core::ffi::c_int = 0;
                let mut N: ::core::ffi::c_int = 0;
                let mut K: ::core::ffi::c_int = 0;
                let mut alpha: ::core::ffi::c_double = 0.;
                let mut beta: ::core::ffi::c_double = 0.;
                let mut invS: *mut *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                let mut LoS: *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<::core::ffi::c_double>();
                let mut C: *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<::core::ffi::c_double>();
                let mut KU: *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<::core::ffi::c_double>();
                let mut H_DC: *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<::core::ffi::c_double>();
                let mut ko: *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<::core::ffi::c_double>();
                let mut Krylov_U_OLP: *mut *mut *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
                let mut inv_RS: *mut *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                let mut sum00: ::core::ffi::c_double = 0.;
                let mut sum10: ::core::ffi::c_double = 0.;
                let mut sum20: ::core::ffi::c_double = 0.;
                let mut sum30: ::core::ffi::c_double = 0.;
                let mut sum: ::core::ffi::c_double = 0.;
                let mut tmp0: ::core::ffi::c_double = 0.;
                let mut tmp1: ::core::ffi::c_double = 0.;
                let mut tmp2: ::core::ffi::c_double = 0.;
                let mut tmp3: ::core::ffi::c_double = 0.;
                let mut Erange: ::core::ffi::c_double = 0.;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                let mut Stime1: ::core::ffi::c_double = 0.;
                let mut Etime1: ::core::ffi::c_double = 0.;
                let mut tmpvec0: *mut *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                let mut tmpvec1: *mut *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                let mut tmpvec2: *mut *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
                OMPID = omp_get_thread_num();
                Nthrds = omp_get_num_threads();
                Nprocs = omp_get_num_procs();
                MP = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
                tmpvec0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::EKC_core_size_max as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_14201: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::EKC_core_size_max {
                        'port_c_scope_44470: {
                            let fresh11 = &raw mut *tmpvec0.offset(i as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Msize2_max as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                tmpvec1 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::EKC_core_size_max as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_14203: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::EKC_core_size_max {
                        'port_c_scope_44431: {
                            let fresh12 = &raw mut *tmpvec1.offset(i as isize);
                            *fresh12 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Msize2_max as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                tmpvec2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::EKC_core_size_max as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_14205: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::EKC_core_size_max {
                        'port_c_scope_44392: {
                            let fresh13 = &raw mut *tmpvec2.offset(i as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Msize2_max as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                if firsttime != 0 && OMPID == 0 as ::core::ffi::c_int {
                    'port_c_scope_44319: {
                        PrintMemory(
                            b"Krylov: tmpvec0\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                .wrapping_mul(CGlobals::EKC_core_size_max as usize)
                                .wrapping_mul(Msize2_max as usize)
                                as ::core::ffi::c_long,
                            NULL.cast::<::core::ffi::c_char>(),
                        );
                        PrintMemory(
                            b"Krylov: tmpvec1\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                .wrapping_mul(CGlobals::EKC_core_size_max as usize)
                                .wrapping_mul(Msize2_max as usize)
                                as ::core::ffi::c_long,
                            NULL.cast::<::core::ffi::c_char>(),
                        );
                        PrintMemory(
                            b"Krylov: tmpvec2\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                .wrapping_mul(CGlobals::EKC_core_size_max as usize)
                                .wrapping_mul(Msize2_max as usize)
                                as ::core::ffi::c_long,
                            NULL.cast::<::core::ffi::c_char>(),
                        );
                    }
                }
                'port_c_scope_14207: {
                    Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_14316: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            Anum = 1 as ::core::ffi::c_int;
                            'port_c_scope_14321: {
                                i = 0 as ::core::ffi::c_int;
                                while i
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_44217: {
                                        *MP.offset(i as isize) = Anum;
                                        Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(i as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                        Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    }
                                    i += 1;
                                }
                            }
                            NUM = Anum - 1 as ::core::ffi::c_int;
                            n2 = NUM + 40 as ::core::ffi::c_int;
                            if *Msize.offset(Mc_AN as isize) < *Msize3.offset(Mc_AN as isize) {
                                csize = *Msize3.offset(Mc_AN as isize) + 40 as ::core::ffi::c_int;
                            } else {
                                csize = *Msize.offset(Mc_AN as isize) + 40 as ::core::ffi::c_int;
                            }
                            KU_d1 = *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                * *Msize2.offset(Mc_AN as isize);
                            KU_d2 = *Msize2.offset(Mc_AN as isize);
                            H_DC = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(csize as size_t)
                                    .wrapping_mul(csize as size_t),
                            ) as *mut ::core::ffi::c_double;
                            ko = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(csize as size_t),
                            ) as *mut ::core::ffi::c_double;
                            C = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(csize as size_t)
                                    .wrapping_mul(csize as size_t),
                            ) as *mut ::core::ffi::c_double;
                            KU = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (*Msize2.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int)
                                            as size_t,
                                    )
                                    .wrapping_mul(*Msize3.offset(Mc_AN as isize) as size_t),
                            ) as *mut ::core::ffi::c_double;
                            if SCF_iter == 1 as ::core::ffi::c_int
                                && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                                && CGlobals::EKC_Exact_invS_flag == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_40621: {
                                    LoS = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (*Msize2.offset(Mc_AN as isize)
                                                    + 3 as ::core::ffi::c_int)
                                                    as size_t,
                                            )
                                            .wrapping_mul(
                                                (*Msize2.offset(Mc_AN as isize)
                                                    + 3 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    invS = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*Msize2.offset(Mc_AN as isize)
                                                    + 3 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_43383: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *Msize2.offset(Mc_AN as isize)
                                            + 3 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_43966: {
                                                let fresh14 = &raw mut *invS.offset(i as isize);
                                                *fresh14 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*Msize2.offset(Mc_AN as isize)
                                                        + 3 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                            }
                                            i += 1;
                                        }
                                    }
                                    if measure_time == 1 as ::core::ffi::c_int {
                                        dtime(&raw mut Stime1);
                                    }
                                    Inverse_S_by_Cholesky(Mc_AN, OLP0, invS, MP, NUM, LoS);
                                    if measure_time == 1 as ::core::ffi::c_int
                                        && OMPID == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_43388: {
                                            dtime(&raw mut Etime1);
                                            (*time2) += Etime1 - Stime1;
                                        }
                                    }
                                }
                            } else if SCF_iter == 1 as ::core::ffi::c_int
                                && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                                && CGlobals::EKC_invS_flag == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_40624: {
                                    Krylov_U_OLP = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                *CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_40626: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                                            'port_c_scope_43231: {
                                                let fresh15 =
                                                    &raw mut *Krylov_U_OLP.offset(i as isize);
                                                *fresh15 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            *CGlobals::EKC_core_size
                                                                .offset(Mc_AN as isize)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_43233: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::EKC_core_size
                                                        .offset(Mc_AN as isize)
                                                    {
                                                        'port_c_scope_43237: {
                                                            let fresh16 = &raw mut *(*Krylov_U_OLP
                                                                .offset(i as isize))
                                                            .offset(j as isize);
                                                            *fresh16 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (*Msize2
                                                                        .offset(Mc_AN as isize)
                                                                        + 3 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                            'port_c_scope_43239: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < *Msize2
                                                                    .offset(Mc_AN as isize)
                                                                    + 3 as ::core::ffi::c_int
                                                                {
                                                                    *(*(*Krylov_U_OLP
                                                                        .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize) = 0.0f64;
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
                                    inv_RS = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            )
                                            .wrapping_mul(
                                                *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_40628: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i
                                            < (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                                + 1 as ::core::ffi::c_int)
                                                * *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                        {
                                            'port_c_scope_43148: {
                                                let fresh17 = &raw mut *inv_RS.offset(i as isize);
                                                *fresh17 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                )
                                                .wrapping_mul(
                                                    *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                            }
                                            i += 1;
                                        }
                                    }
                                    if measure_time == 1 as ::core::ffi::c_int {
                                        dtime(&raw mut Stime1);
                                    }
                                    Krylov_IOLP(
                                        Mc_AN,
                                        OLP0,
                                        Krylov_U_OLP,
                                        inv_RS,
                                        MP,
                                        Msize2,
                                        Msize4,
                                        Msize2_max,
                                        tmpvec0,
                                        tmpvec1,
                                    );
                                    if measure_time == 1 as ::core::ffi::c_int
                                        && OMPID == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_40633: {
                                            dtime(&raw mut Etime1);
                                            (*time2) += Etime1 - Stime1;
                                        }
                                    }
                                }
                            }
                            'port_c_scope_14332: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= CGlobals::SpinP_switch {
                                    'port_c_scope_14602: {
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        if SCF_iter == 1 as ::core::ffi::c_int
                                            && *Msize3.offset(Mc_AN as isize)
                                                < *Msize2.offset(Mc_AN as isize)
                                        {
                                            'port_c_scope_21868: {
                                                Generate_pMatrix(
                                                    myid,
                                                    spin,
                                                    Mc_AN,
                                                    Hks,
                                                    OLP0,
                                                    invS,
                                                    CGlobals::Krylov_U,
                                                    Krylov_U_OLP,
                                                    inv_RS,
                                                    MP,
                                                    Msize,
                                                    Msize2,
                                                    Msize3,
                                                    Msize4,
                                                    Msize2_max,
                                                    tmpvec0,
                                                    tmpvec1,
                                                    tmpvec2,
                                                );
                                            }
                                        } else if SCF_iter == 1 as ::core::ffi::c_int {
                                            'port_c_scope_21871: {
                                                Generate_pMatrix2(
                                                    myid,
                                                    spin,
                                                    Mc_AN,
                                                    Hks,
                                                    OLP0,
                                                    CGlobals::Krylov_U,
                                                    MP,
                                                    Msize,
                                                    Msize2,
                                                    Msize3,
                                                    tmpvec1,
                                                );
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_21845: {
                                                dtime(&raw mut Etime1);
                                                (*time3) += Etime1 - Stime1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        if CGlobals::recalc_EM == 1 as ::core::ffi::c_int
                                            || SCF_iter == 1 as ::core::ffi::c_int
                                            || recalc_flag == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_16314: {
                                                Embedding_Matrix(
                                                    spin,
                                                    Mc_AN,
                                                    Hks,
                                                    CGlobals::Krylov_U,
                                                    CGlobals::EC_matrix,
                                                    MP,
                                                    Msize,
                                                    Msize2,
                                                    Msize3,
                                                    tmpvec1,
                                                );
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_16291: {
                                                dtime(&raw mut Etime1);
                                                (*time4) += Etime1 - Stime1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        'port_c_scope_14610: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_16012: {
                                                    ig = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                        .offset(i as isize);
                                                    ian = *CGlobals::Spe_Total_CNO.offset(
                                                        *CGlobals::WhatSpecies.offset(ig as isize)
                                                            as isize,
                                                    );
                                                    Anum = *MP.offset(i as isize)
                                                        - 1 as ::core::ffi::c_int;
                                                    ih = *CGlobals::S_G2M.offset(ig as isize);
                                                    'port_c_scope_16017: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_16021: {
                                                                kl = *(*(*CGlobals::RMI1
                                                                    .offset(Mc_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                jg = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(j as isize);
                                                                jan = *CGlobals::Spe_Total_CNO
                                                                    .offset(
                                                                        *CGlobals::WhatSpecies
                                                                            .offset(jg as isize)
                                                                            as isize,
                                                                    );
                                                                Bnum = *MP.offset(j as isize)
                                                                    - 1 as ::core::ffi::c_int;
                                                                if 0 as ::core::ffi::c_int <= kl {
                                                                    'port_c_scope_16028: {
                                                                        'port_c_scope_16085: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_16089: {
                                                                                    'port_c_scope_16090: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_16094: {
                                                                                                *H_DC
                                                                                            .offset(
                                                                                                ((Anum + m) * *Msize.offset(Mc_AN as isize) + Bnum
                                                                                                    + n) as isize,
                                                                                            ) = *(*(*(*(*Hks.offset(spin as isize))
                                                                                            .offset(ih as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize);
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_16029: {
                                                                        'port_c_scope_16030: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_16034: {
                                                                                    'port_c_scope_16035: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_16039: {
                                                                                                *H_DC
                                                                                            .offset(
                                                                                                ((Anum + m) * *Msize.offset(Mc_AN as isize) + Bnum
                                                                                                    + n) as isize,
                                                                                            ) = 0.0f64;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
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
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_15987: {
                                                dtime(&raw mut Etime1);
                                                (*time5) += Etime1 - Stime1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        'port_c_scope_14613: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < *Msize.offset(Mc_AN as isize) {
                                                'port_c_scope_15904: {
                                                    'port_c_scope_15905: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < *Msize3.offset(Mc_AN as isize) {
                                                            'port_c_scope_15909: {
                                                                *KU.offset(
                                                                    (j * *Msize
                                                                        .offset(Mc_AN as isize)
                                                                        + i)
                                                                        as isize,
                                                                ) = *(*(*CGlobals::Krylov_U
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(
                                                                    (j * *Msize2
                                                                        .offset(Mc_AN as isize)
                                                                        + i
                                                                        + 1 as ::core::ffi::c_int)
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
                                        alpha = 1.0f64;
                                        beta = 0.0f64;
                                        M = *Msize.offset(Mc_AN as isize);
                                        N = *Msize3.offset(Mc_AN as isize);
                                        K = *Msize.offset(Mc_AN as isize);
                                        lda = M;
                                        ldb = K;
                                        ldc = *Msize.offset(Mc_AN as isize);
                                        dgemm_(
                                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            &raw mut M,
                                            &raw mut N,
                                            &raw mut K,
                                            &raw mut alpha,
                                            H_DC,
                                            &raw mut lda,
                                            KU,
                                            &raw mut ldb,
                                            &raw mut beta,
                                            C,
                                            &raw mut ldc,
                                        );
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_15802: {
                                                dtime(&raw mut Etime1);
                                                (*time6) += Etime1 - Stime1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        alpha = 1.0f64;
                                        beta = 0.0f64;
                                        M = *Msize3.offset(Mc_AN as isize);
                                        N = *Msize3.offset(Mc_AN as isize);
                                        K = *Msize.offset(Mc_AN as isize);
                                        lda = K;
                                        ldb = K;
                                        ldc = *Msize3.offset(Mc_AN as isize);
                                        dgemm_(
                                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            &raw mut M,
                                            &raw mut N,
                                            &raw mut K,
                                            &raw mut alpha,
                                            KU,
                                            &raw mut lda,
                                            C,
                                            &raw mut ldb,
                                            &raw mut beta,
                                            H_DC,
                                            &raw mut ldc,
                                        );
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_15693: {
                                                dtime(&raw mut Etime1);
                                                (*time7) += Etime1 - Stime1;
                                            }
                                        }
                                        m = *(*(*CGlobals::Krylov_U.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                            as ::core::ffi::c_int;
                                        'port_c_scope_14636: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < m {
                                                'port_c_scope_15648: {
                                                    *H_DC.offset(
                                                        (i * *Msize3.offset(Mc_AN as isize) + i)
                                                            as isize,
                                                    ) = 1.0e+3f64;
                                                }
                                                i += 1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        'port_c_scope_14638: {
                                            i = *Msize3.offset(Mc_AN as isize)
                                                - 1 as ::core::ffi::c_int;
                                            while 0 as ::core::ffi::c_int <= i {
                                                'port_c_scope_15538: {
                                                    'port_c_scope_15539: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < *Msize3.offset(Mc_AN as isize) {
                                                            'port_c_scope_15543: {
                                                                *H_DC.offset(
                                                                    ((i + 1 as ::core::ffi::c_int)
                                                                        * (*Msize3.offset(
                                                                            Mc_AN as isize,
                                                                        ) + 1
                                                                            as ::core::ffi::c_int)
                                                                        + (j + 1
                                                                            as ::core::ffi::c_int))
                                                                        as isize,
                                                                ) = *H_DC.offset(
                                                                    (i * *Msize3
                                                                        .offset(Mc_AN as isize)
                                                                        + j)
                                                                        as isize,
                                                                )
                                                                    + *(*(*(*CGlobals::EC_matrix
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (j + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i -= 1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_15513: {
                                                dtime(&raw mut Etime1);
                                                (*time8) += Etime1 - Stime1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        Eigen_lapack2(
                                            H_DC,
                                            *Msize3.offset(Mc_AN as isize)
                                                + 1 as ::core::ffi::c_int,
                                            ko,
                                            *Msize3.offset(Mc_AN as isize),
                                            *Msize3.offset(Mc_AN as isize),
                                        );
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_15445: {
                                                dtime(&raw mut Etime1);
                                                (*time9) += Etime1 - Stime1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        alpha = 1.0f64;
                                        beta = 0.0f64;
                                        M = *Msize3.offset(Mc_AN as isize);
                                        N = *Msize.offset(Mc_AN as isize);
                                        K = *Msize3.offset(Mc_AN as isize);
                                        lda = K;
                                        ldb = N;
                                        ldc = *Msize3.offset(Mc_AN as isize);
                                        dgemm_(
                                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            b"T\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            &raw mut M,
                                            &raw mut N,
                                            &raw mut K,
                                            &raw mut alpha,
                                            H_DC,
                                            &raw mut lda,
                                            KU,
                                            &raw mut ldb,
                                            &raw mut beta,
                                            C,
                                            &raw mut ldc,
                                        );
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_15311: {
                                                dtime(&raw mut Etime1);
                                                (*time10) += Etime1 - Stime1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int {
                                            dtime(&raw mut Stime1);
                                        }
                                        'port_c_scope_14655: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= *Msize3.offset(Mc_AN as isize) {
                                                'port_c_scope_15265: {
                                                    *(*(*EVal.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(
                                                        (i - 1 as ::core::ffi::c_int) as isize,
                                                    ) = *ko.offset(i as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        Erange = 0.367493245f64;
                                        i = 0 as ::core::ffi::c_int;
                                        ip = 0 as ::core::ffi::c_int;
                                        po1 = 0 as ::core::ffi::c_int;
                                        loop {
                                            'port_c_scope_15200: {
                                                if CGlobals::ChemP - Erange
                                                    < *(*(*EVal.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(i as isize)
                                                {
                                                    'port_c_scope_15220: {
                                                        ip = i;
                                                        po1 = 1 as ::core::ffi::c_int;
                                                    }
                                                }
                                                i += 1;
                                            }
                                            if !(po1 == 0 as ::core::ffi::c_int
                                                && i < *Msize3.offset(Mc_AN as isize))
                                            {
                                                break;
                                            }
                                        }
                                        *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize) = ip;
                                        i = 0 as ::core::ffi::c_int;
                                        ip = *Msize3.offset(Mc_AN as isize)
                                            - 1 as ::core::ffi::c_int;
                                        po1 = 0 as ::core::ffi::c_int;
                                        loop {
                                            'port_c_scope_15120: {
                                                if CGlobals::ChemP + Erange
                                                    < *(*(*EVal.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(i as isize)
                                                {
                                                    'port_c_scope_15141: {
                                                        ip = i;
                                                        po1 = 1 as ::core::ffi::c_int;
                                                    }
                                                }
                                                i += 1;
                                            }
                                            if !(po1 == 0 as ::core::ffi::c_int
                                                && i < *Msize3.offset(Mc_AN as isize))
                                            {
                                                break;
                                            }
                                        }
                                        *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) = ip;
                                        n2 = *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                            - *(*LO_TC.offset(spin as isize))
                                                .offset(Mc_AN as isize)
                                            + 3 as ::core::ffi::c_int;
                                        if n2 < 1 as ::core::ffi::c_int {
                                            n2 = 1 as ::core::ffi::c_int;
                                        }
                                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        'port_c_scope_14671: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_14702: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    Bnum = *MP.offset(h_AN as isize)
                                                        - 1 as ::core::ffi::c_int;
                                                    'port_c_scope_14707: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno1 {
                                                            'port_c_scope_14711: {
                                                                'port_c_scope_14712: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tno2 {
                                                                        'port_c_scope_14716: {
                                                                            'port_c_scope_14717: {
                                                                                i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                                while i1
                                                                            < *(*LO_TC.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            )
                                                                        {
                                                                            'port_c_scope_14864: {
                                                                                tmp1 = *C
                                                                                    .offset(
                                                                                        (i * *Msize3.offset(Mc_AN as isize) + i1) as isize,
                                                                                    )
                                                                                    * *C
                                                                                        .offset(
                                                                                            ((Bnum + j) * *Msize3.offset(Mc_AN as isize) + i1)
                                                                                                as isize,
                                                                                        );
                                                                                *(*(*(*(*CDM.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) += tmp1;
                                                                                *(*(*(*(*EDM.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    += tmp1
                                                                                        * *(*(*EVal.offset(spin as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(i1 as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                            }
                                                                            let fresh18 = &raw mut *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                            *fresh18 = malloc(
                                                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                            .wrapping_mul(n2 as size_t),
                                                                    ) as *mut ::core::ffi::c_double;
                                                                            'port_c_scope_14719: {
                                                                                i1 = *(*LO_TC
                                                                                    .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                );
                                                                                while i1
                                                                            <= *(*HO_TC.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            )
                                                                        {
                                                                            'port_c_scope_14723: {
                                                                                *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(
                                                                                        (i1
                                                                                            - *(*LO_TC.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize)) as isize,
                                                                                    ) = *C
                                                                                    .offset(
                                                                                        (i * *Msize3.offset(Mc_AN as isize) + i1) as isize,
                                                                                    )
                                                                                    * *C
                                                                                        .offset(
                                                                                            ((Bnum + j) * *Msize3.offset(Mc_AN as isize) + i1)
                                                                                                as isize,
                                                                                        );
                                                                            }
                                                                            i1 += 1;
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
                                                h_AN += 1;
                                            }
                                        }
                                        if measure_time == 1 as ::core::ffi::c_int
                                            && OMPID == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_14674: {
                                                dtime(&raw mut Etime1);
                                                (*time11) += Etime1 - Stime1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                            free(H_DC as *mut ::core::ffi::c_void);
                            free(ko as *mut ::core::ffi::c_void);
                            free(C as *mut ::core::ffi::c_void);
                            free(KU as *mut ::core::ffi::c_void);
                            if SCF_iter == 1 as ::core::ffi::c_int
                                && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                                && CGlobals::EKC_Exact_invS_flag == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_14360: {
                                    free(LoS as *mut ::core::ffi::c_void);
                                    'port_c_scope_14503: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *Msize2.offset(Mc_AN as isize)
                                            + 3 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_14515: {
                                                free(*invS.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(invS as *mut ::core::ffi::c_void);
                                }
                            } else if SCF_iter == 1 as ::core::ffi::c_int
                                && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                                && CGlobals::EKC_invS_flag == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_14363: {
                                    'port_c_scope_14364: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                                            'port_c_scope_14423: {
                                                'port_c_scope_14424: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::EKC_core_size
                                                        .offset(Mc_AN as isize)
                                                    {
                                                        'port_c_scope_14439: {
                                                            free(
                                                                *(*Krylov_U_OLP.offset(i as isize))
                                                                    .offset(j as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                free(*Krylov_U_OLP.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(Krylov_U_OLP as *mut ::core::ffi::c_void);
                                    'port_c_scope_14366: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i
                                            < (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                                + 1 as ::core::ffi::c_int)
                                                * *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                        {
                                            'port_c_scope_14378: {
                                                free(*inv_RS.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(inv_RS as *mut ::core::ffi::c_void);
                                }
                            }
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += Nthrds;
                    }
                }
                free(MP as *mut ::core::ffi::c_void);
                'port_c_scope_14209: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::EKC_core_size_max {
                        'port_c_scope_14286: {
                            free(*tmpvec0.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(tmpvec0 as *mut ::core::ffi::c_void);
                'port_c_scope_14211: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::EKC_core_size_max {
                        'port_c_scope_14256: {
                            free(*tmpvec1.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(tmpvec1 as *mut ::core::ffi::c_void);
                'port_c_scope_14213: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::EKC_core_size_max {
                        'port_c_scope_14225: {
                            free(*tmpvec2.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(tmpvec2 as *mut ::core::ffi::c_void);
            }
        });
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_14155: {
            dtime(&raw mut Etime2);
            time16 = Etime2 - Stime2;
        }
    }
    if firsttime != 0 {
        'port_c_scope_13984: {
            Residues_size = 1 as ::core::ffi::c_int;
            'port_c_scope_13986: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_14015: {
                        'port_c_scope_14016: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_14020: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wan as isize);
                                    'port_c_scope_14024: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_14028: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                n2 = *(*HO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    - *(*LO_TC.offset(spin as isize))
                                                        .offset(Mc_AN as isize)
                                                    + 3 as ::core::ffi::c_int;
                                                Residues_size += tno1 * tno2 * n2;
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
            PrintMemory(
                b"Krylov: Residues\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Residues_size as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    crate::port_openmp::parallel(&|| {
        // Original C1343 private bindings; the join precedes the original continuation.
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut spin: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut wanA: ::core::ffi::c_int = 0;
        let mut tno1: ::core::ffi::c_int = 0;
        let mut i1: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut wanB: ::core::ffi::c_int = 0;
        let mut tno2: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        'port_c_scope_10493: {
            OMPID = omp_get_thread_num();
            Nthrds = omp_get_num_threads();
            Nprocs = omp_get_num_procs();
            'port_c_scope_13587: {
                Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_13591: {
                        dtime(&raw mut Stime_atom);
                        'port_c_scope_13593: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_13615: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_13619: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1
                                            <= *Msize3.offset(Mc_AN as isize)
                                                + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_13877: {
                                                *(*(*PDOS_DC.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(i1 as isize) = 0.0f64;
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    'port_c_scope_13620: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_13624: {
                                                'port_c_scope_13625: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_13629: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            wanB = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wanB as isize);
                                                            'port_c_scope_13633: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_13637: {
                                                                        tmp1 = *(*(*(*OLP0
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        *(*(*PDOS_DC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) += tmp1
                                                                        * *(*(*(*(*CDM.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        *(*(*PDOS_DC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) += tmp1
                                                                        * *(*(*(*(*EDM
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                        'port_c_scope_13641: {
                                                                            i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                            while i1
                                                                            < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                                                - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                                                + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_13645: {
                                                                                *(*(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                    .offset((i1 + 2 as ::core::ffi::c_int) as isize)
                                                                                    += *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(i1 as isize) * tmp1;
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                        }
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        h_AN += 1;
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
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += Nthrds;
                }
            }
        }
    });
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_13567: {
            dtime(&raw mut Etime1);
            time12 += Etime1 - Stime1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    My_TZ = 0.0f64;
    'port_c_scope_10497: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_13517: {
                Gc_AN = *CGlobals::M2G.offset(i as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                My_TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_TZ as *const ::core::ffi::c_void,
        &raw mut TZ as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    po = 0 as ::core::ffi::c_int;
    loopN = 0 as ::core::ffi::c_int;
    ChemP_MAX = 10.0f64;
    ChemP_MIN = -10.0f64;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spin_degeneracy = 2.0f64;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        spin_degeneracy = 1.0f64;
    }
    loop {
        'port_c_scope_13109: {
            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
            My_Num_State = 0.0f64;
            'port_c_scope_13123: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_13232: {
                        'port_c_scope_13233: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_13237: {
                                    dtime(&raw mut Stime_atom);
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    My_Num_State += spin_degeneracy
                                        * *(*(*PDOS_DC.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    'port_c_scope_13241: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *(*HO_TC.offset(spin as isize))
                                            .offset(Mc_AN as isize)
                                            - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_13263: {
                                                x = (*(*(*EVal.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(
                                                    (i + *(*LO_TC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                        as isize,
                                                ) - CGlobals::ChemP)
                                                    * CGlobals::Beta;
                                                if x <= -max_x {
                                                    x = -max_x;
                                                }
                                                if max_x <= x {
                                                    x = max_x;
                                                }
                                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                My_Num_State += spin_degeneracy
                                                    * FermiF
                                                    * *(*(*PDOS_DC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset((i + 2 as ::core::ffi::c_int) as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    dtime(&raw mut Etime_atom);
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                }
                                spin += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            MPI_Allreduce(
                &raw mut My_Num_State as *const ::core::ffi::c_void,
                &raw mut Num_State as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            Dnum = TZ - Num_State - CGlobals::system_charge;
            if 0.0f64 <= Dnum {
                ChemP_MIN = CGlobals::ChemP;
            } else {
                ChemP_MAX = CGlobals::ChemP;
            }
            if fabs(Dnum) < 1.0e-11f64 {
                po = 1 as ::core::ffi::c_int;
            }
            if myid == Host_ID && 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_13134: {
                    printf(
                        b"  ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0" as *const u8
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
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_13092: {
            dtime(&raw mut Etime1);
            time13 += Etime1 - Stime1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    My_Eele0[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_Eele0[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_10510: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_12836: {
                'port_c_scope_12837: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_12841: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            My_Eele0[spin as usize] += *(*(*PDOS_DC.offset(spin as isize))
                                .offset(Mc_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                            'port_c_scope_12845: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_12867: {
                                        x = (*(*(*EVal.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(
                                            (i + *(*LO_TC.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                                as isize,
                                        ) - CGlobals::ChemP)
                                            * CGlobals::Beta;
                                        if x <= -max_x {
                                            x = -max_x;
                                        }
                                        if max_x <= x {
                                            x = max_x;
                                        }
                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                        My_Eele0[spin as usize] += FermiF
                                            * *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(
                                                (i + *(*LO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    as isize,
                                            )
                                            * *(*(*PDOS_DC.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset((i + 2 as ::core::ffi::c_int) as isize);
                                    }
                                    i += 1;
                                }
                            }
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_10511: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_12782: {
                MPI_Barrier(CGlobals::mpi_comm_level1);
                MPI_Allreduce(
                    (&raw mut My_Eele0 as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    Eele0.offset(spin as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_12764: {
            *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                *Eele0.offset(0 as ::core::ffi::c_int as isize);
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_12746: {
            dtime(&raw mut Etime1);
            time14 += Etime1 - Stime1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    crate::port_openmp::parallel(&|| {
        // Original C1530 private bindings; the join precedes the original continuation.
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut spin: ::core::ffi::c_int = 0;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut wanA: ::core::ffi::c_int = 0;
        let mut tno1: ::core::ffi::c_int = 0;
        let mut i1: ::core::ffi::c_int = 0;
        let mut x: ::core::ffi::c_double = 0.;
        let mut FermiF: ::core::ffi::c_double = 0.;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut wanB: ::core::ffi::c_int = 0;
        let mut tno2: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        'port_c_scope_10515: {
            OMPID = omp_get_thread_num();
            Nthrds = omp_get_num_threads();
            Nprocs = omp_get_num_procs();
            'port_c_scope_12335: {
                Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_12339: {
                        'port_c_scope_12340: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_12344: {
                                    dtime(&raw mut Stime_atom);
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_12349: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1
                                            < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                - *(*LO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12373: {
                                                x = (*(*(*EVal.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(
                                                    (i1 + *(*LO_TC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                        as isize,
                                                ) - CGlobals::ChemP)
                                                    * CGlobals::Beta;
                                                if x <= -max_x {
                                                    x = -max_x;
                                                }
                                                if max_x <= x {
                                                    x = max_x;
                                                }
                                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                'port_c_scope_12378: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_12382: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            wanB = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wanB as isize);
                                                            'port_c_scope_12386: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno1 {
                                                                    'port_c_scope_12390: {
                                                                        'port_c_scope_12391: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_12395: {
                                                                                    tmp1 = FermiF
                                                                                    * *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(i1 as isize);
                                                                                    *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) += tmp1;
                                                                                    *(*(*(*(*EDM.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    += tmp1
                                                                                        * *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                            .offset(
                                                                                                (i1
                                                                                                    + *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize))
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
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    dtime(&raw mut Etime_atom);
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                }
                                spin += 1;
                            }
                        }
                    }
                    Mc_AN += Nthrds;
                }
            }
        }
    });
    My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_10518: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_12138: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_12142: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_12146: {
                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize)).offset(j as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            'port_c_scope_12150: {
                                k = 0 as ::core::ffi::c_int;
                                while k < tnoA {
                                    'port_c_scope_12154: {
                                        'port_c_scope_12155: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l < tnoB {
                                                'port_c_scope_12159: {
                                                    'port_c_scope_12160: {
                                                        spin = 0 as ::core::ffi::c_int;
                                                        while spin <= CGlobals::SpinP_switch {
                                                            'port_c_scope_12164: {
                                                                My_Eele1[spin as usize] +=
                                                                    *(*(*(*(*CDM
                                                                        .offset(spin as isize))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                        * *(*(*(*(*Hks.offset(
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
    'port_c_scope_10520: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_12078: {
                MPI_Allreduce(
                    (&raw mut My_Eele1 as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    Eele1.offset(spin as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_12060: {
            *Eele1.offset(1 as ::core::ffi::c_int as isize) =
                *Eele1.offset(0 as ::core::ffi::c_int as isize);
        }
    }
    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
        'port_c_scope_12017: {
            printf(
                b"  Eele00=%15.12f Eele01=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Eele0.offset(0 as ::core::ffi::c_int as isize),
                *Eele0.offset(1 as ::core::ffi::c_int as isize),
            );
            printf(
                b"  Eele10=%15.12f Eele11=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Eele1.offset(0 as ::core::ffi::c_int as isize),
                *Eele1.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_11997: {
            dtime(&raw mut Etime1);
            time15 += Etime1 - Stime1;
        }
    }
    if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11158: {
            Save_DOS_Col(Residues, OLP0, EVal, LO_TC, HO_TC);
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_11071: {
            printf(
                b"myid=%2d time1 =%5.3f time2 =%5.3f time3 =%5.3f time4 =%5.3f time5 =%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1,
                time2,
                time3,
                time4,
                time5,
            );
            printf(
                b"myid=%2d time6 =%5.3f time7 =%5.3f time8 =%5.3f time9 =%5.3f time10=%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time6,
                time7,
                time8,
                time9,
                time10,
            );
            printf(
                b"myid=%2d time11=%5.3f time12=%5.3f time13=%5.3f time14=%5.3f time15=%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time11,
                time12,
                time13,
                time14,
                time15,
            );
            printf(
                b"myid=%2d time16=%5.3f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time16,
            );
        }
    }
    free(Msize as *mut ::core::ffi::c_void);
    free(Msize2 as *mut ::core::ffi::c_void);
    free(Msize3 as *mut ::core::ffi::c_void);
    free(Msize4 as *mut ::core::ffi::c_void);
    'port_c_scope_10530: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_11019: {
                free(*LO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(LO_TC as *mut ::core::ffi::c_void);
    'port_c_scope_10532: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_10986: {
                free(*HO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(HO_TC as *mut ::core::ffi::c_void);
    'port_c_scope_10534: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10928: {
                'port_c_scope_10929: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_10944: {
                            free(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*EVal.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EVal as *mut ::core::ffi::c_void);
    'port_c_scope_10536: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10658: {
                'port_c_scope_10659: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_10674: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_10854: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_10855: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                            }
                            'port_c_scope_10676: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_10695: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_10798: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_10799: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        'port_c_scope_10697: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_10721: {
                                                    'port_c_scope_10722: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_10750: {
                                                                free(
                                                                    *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*Residues.offset(spin as isize))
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
                                            *(*(*Residues.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*Residues.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*Residues.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Residues as *mut ::core::ffi::c_void);
    'port_c_scope_10538: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10597: {
                'port_c_scope_10598: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_10614: {
                            free(*(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*PDOS_DC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(PDOS_DC as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_10554: {
            printf(
                b"total time=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time0,
            );
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    return time0;
}
macro_rules! Port_indices {
    ($($index:ident),+) => { $(let mut $index: ::core::ffi::c_int = 0;)+ };
}
macro_rules! Port_entries {
    ($serial:ident, $threaded:ident, $body:ident, $($arg:ident: $ty:ty),+) => {
        unsafe extern "C" fn $serial($($arg: $ty),+) { $body(false, ($($arg),+)); }
        unsafe extern "C" fn $threaded($($arg: $ty),+) { $body(true, ($($arg),+)); }
    };
}
Port_entries!(Generate_pMatrix, Generate_pMatrix_trd, Port_Generate_pMatrix, myid: i32, spin: i32, Mc_AN: i32, Hks: *mut *mut *mut Port_products::Matrix, OLP0: *mut *mut Port_products::Matrix, invS: Port_products::Matrix, Krylov_U: *mut Port_products::Matrix, Krylov_U_OLP: *mut Port_products::Matrix, inv_RS: Port_products::Matrix, MP: *mut i32, Msize: *mut i32, Msize2: *mut i32, Msize3: *mut i32, Msize4: *mut i32, Msize2_max: i32, tmpvec0: Port_products::Matrix, tmpvec1: Port_products::Matrix, tmpvec2: Port_products::Matrix);
Port_entries!(Generate_pMatrix2, Generate_pMatrix2_trd, Port_Generate_pMatrix2, myid: i32, spin: i32, Mc_AN: i32, Hks: *mut *mut *mut Port_products::Matrix, OLP0: *mut *mut Port_products::Matrix, Krylov_U: *mut Port_products::Matrix, MP: *mut i32, Msize: *mut i32, Msize2: *mut i32, Msize3: *mut i32, tmpvec1: Port_products::Matrix);

macro_rules! Port_embedding {
    ($serial:ident, $threaded:ident, $($arg:ident: $ty:ty),+) => {
        unsafe extern "C" fn $serial($($arg: $ty,)+ tmpvec1: Port_products::Matrix) {
            Port_products::embed($($arg,)+ tmpvec1, None);
        }
        unsafe extern "C" fn $threaded($($arg: $ty,)+ tmpvec: Port_products::Matrix,
                EKC_core_size_max: i32, Msize2_max: i32) {
            Port_products::embed($($arg,)+ tmpvec, Some((EKC_core_size_max, Msize2_max)));
        }
    };
}
Port_embedding!(Embedding_Matrix, Embedding_Matrix_trd, spin: i32,
    Mc_AN: i32,
    Hks: *mut *mut *mut Port_products::Matrix,
    Krylov_U: *mut Port_products::Matrix,
    EC_matrix: *mut *mut Port_products::Matrix,
    MP: *mut i32,
    Msize: *mut i32,
    Msize2: *mut i32,
    Msize3: *mut i32);
Port_entries!(Krylov_IOLP, Krylov_IOLP_trd, Port_Krylov_IOLP, Mc_AN: i32, OLP0: *mut *mut Port_products::Matrix, Krylov_U_OLP: *mut Port_products::Matrix, inv_RS: Port_products::Matrix, MP: *mut i32, Msize2: *mut i32, Msize4: *mut i32, Msize2_max: i32, tmpvec0: Port_products::Matrix, tmpvec1: Port_products::Matrix);
Port_entries!(S_orthonormalize_vec, S_orthonormalize_vec_trd, Port_S_orthonormalize_vec, Mc_AN: i32, ct_on: i32, vec: Port_products::Matrix, workvec: Port_products::Matrix, OLP0: *mut *mut Port_products::Matrix, tmpmat0: Port_products::Matrix, ko: *mut f64, iko: *mut f64, MP: *mut i32, Msize2: *mut i32);
unsafe extern "C" fn Inverse_S_by_Cholesky(
    mut Mc_AN: ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut invS: *mut *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut NUM: ::core::ffi::c_int,
    mut LoS: *mut ::core::ffi::c_double,
) {
    let mut UPLO: *mut ::core::ffi::c_char =
        b"U\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut N: INTEGER = 0;
    let mut lda: INTEGER = 0;
    let mut info: INTEGER = 0;
    let mut lwork: INTEGER = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut time1: ::core::ffi::c_int = 0;
    let mut time2: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    N = NUM as INTEGER;
    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
    'port_c_scope_43444: {
        i = 0 as ::core::ffi::c_int;
        while i <= *CGlobals::FNAN.offset(Gc_AN as isize) + *CGlobals::SNAN.offset(Gc_AN as isize) {
            'port_c_scope_43667: {
                ig = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                ian = *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(ig as isize) as isize);
                Anum = *MP.offset(i as isize) - 1 as ::core::ffi::c_int;
                ih = *CGlobals::S_G2M.offset(ig as isize);
                'port_c_scope_43672: {
                    j = 0 as ::core::ffi::c_int;
                    while j
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_43676: {
                            kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize)).offset(i as isize))
                                .offset(j as isize);
                            jg = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(j as isize);
                            jan = *CGlobals::Spe_Total_CNO
                                .offset(*CGlobals::WhatSpecies.offset(jg as isize) as isize);
                            Bnum = *MP.offset(j as isize) - 1 as ::core::ffi::c_int;
                            if 0 as ::core::ffi::c_int <= kl {
                                'port_c_scope_43683: {
                                    'port_c_scope_43734: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m < ian {
                                            'port_c_scope_43738: {
                                                'port_c_scope_43739: {
                                                    n = 0 as ::core::ffi::c_int;
                                                    while n < jan {
                                                        'port_c_scope_43743: {
                                                            *(*invS.offset((Anum + m) as isize))
                                                                .offset((Bnum + n) as isize) =
                                                                *(*(*(*OLP0.offset(ih as isize))
                                                                    .offset(kl as isize))
                                                                .offset(m as isize))
                                                                .offset(n as isize);
                                                        }
                                                        n += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_43684: {
                                    'port_c_scope_43685: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m < ian {
                                            'port_c_scope_43689: {
                                                'port_c_scope_43690: {
                                                    n = 0 as ::core::ffi::c_int;
                                                    while n < jan {
                                                        'port_c_scope_43694: {
                                                            *(*invS.offset((Anum + m) as isize))
                                                                .offset((Bnum + n) as isize) =
                                                                0.0f64;
                                                        }
                                                        n += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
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
    'port_c_scope_43445: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_43619: {
                'port_c_scope_43620: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_43624: {
                            *LoS.offset((j * N as ::core::ffi::c_int + i) as isize) =
                                *(*invS.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    lda = N;
    dpotrf_(UPLO, &raw mut N, LoS, &raw mut lda, &raw mut info);
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_43581: {
            printf(
                b"Error in dpotrf_() which is called from Embedding_Cluster.c  info=%2d\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                info,
            );
        }
    }
    lwork = N;
    dpotri_(UPLO, &raw mut N, LoS, &raw mut lda, &raw mut info);
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_43533: {
            printf(
                b"Error in dpotri_() which is called from Embedding_Cluster.c  info=%2d\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                info,
            );
        }
    }
    'port_c_scope_43452: {
        j = 0 as ::core::ffi::c_int;
        while j < N {
            'port_c_scope_43456: {
                m = (j as INTEGER * N) as ::core::ffi::c_int;
                'port_c_scope_43458: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= j {
                        'port_c_scope_43462: {
                            *(*invS.offset(i as isize)).offset(j as isize) =
                                *LoS.offset((m + i) as isize);
                            *(*invS.offset(j as isize)).offset(i as isize) =
                                *LoS.offset((m + i) as isize);
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    };
}
unsafe extern "C" fn Save_DOS_Col(
    mut Residues: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVal: *mut *mut *mut ::core::ffi::c_double,
    mut LO_TC: *mut *mut ::core::ffi::c_int,
    mut HO_TC: *mut *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_eig: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file_ev: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_11953: {
            printf(
                b"The DOS is supported for a range from -10 to 10 eV for the O(N) Krylov subspace method.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_11909: {
            sprintf(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"%s%s.Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig == NULL.cast() {
                'port_c_scope_11913: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    sprintf(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"%s%s.Dos.vec%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        myid,
    );
    fp_ev = fopen(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_ev == NULL.cast() {
        'port_c_scope_11869: {
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_11198: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11506: {
                'port_c_scope_11507: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_11511: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            fprintf(
                                fp_ev,
                                b"<AN%dAN%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                Gc_AN,
                                spin,
                            );
                            fprintf(
                                fp_ev,
                                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    + 1 as ::core::ffi::c_int,
                            );
                            'port_c_scope_11518: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1
                                    < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                        - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                        + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_11558: {
                                        fprintf(
                                            fp_ev,
                                            b"%4d  %10.6f  \0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            i1,
                                            *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(
                                                (i1 - 1 as ::core::ffi::c_int
                                                    + *(*LO_TC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    as isize,
                                            ),
                                        );
                                        'port_c_scope_11560: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_11572: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_11574: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_11590: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(wanB as isize);
                                                                'port_c_scope_11594: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tno2 {
                                                                        'port_c_scope_11598: {
                                                                            sum
                                                                                += *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i1 as isize)
                                                                                    * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    fprintf(
                                                        fp_ev,
                                                        b"%8.5f\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        sum,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        fprintf(
                                            fp_ev,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                    i1 += 1;
                                }
                            }
                            fprintf(
                                fp_ev,
                                b"AN%dAN%d>\n\0" as *const u8 as *const ::core::ffi::c_char,
                                Gc_AN,
                                spin,
                            );
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    fp_eig = fopen(
        &raw mut file_eig as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_eig != NULL.cast() {
        'port_c_scope_11230: {
            fprintf(
                fp_eig,
                b"mode        5\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"NonCol      0\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::SpinP_switch,
            );
            fprintf(
                fp_eig,
                b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize],
                CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize],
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
            'port_c_scope_11237: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11404: {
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
            'port_c_scope_11241: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_11353: {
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
            'port_c_scope_11246: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_11270: {
                        'port_c_scope_11271: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= MaxL {
                                'port_c_scope_11284: {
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
        }
    }
    if myid == Host_ID {
        'port_c_scope_11213: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
        }
    }
    if !fp_ev.is_null() {
        fclose(fp_ev);
    }
}
unsafe extern "C" fn Krylov_Col_trd(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    static mut recalc_firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    static mut recalc_flag: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut is: ::core::ffi::c_int = 0;
    let mut js: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut NUM0: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut NUM1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Rn2: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut max_size1: ::core::ffi::c_int = 0;
    let mut max_size2: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut P_min: ::core::ffi::c_int = 0;
    let mut m_size: ::core::ffi::c_int = 0;
    let mut q1: ::core::ffi::c_int = 0;
    let mut q2: ::core::ffi::c_int = 0;
    let mut csize: ::core::ffi::c_int = 0;
    let mut Residues_size: ::core::ffi::c_int = 0;
    let mut h_AN1: ::core::ffi::c_int = 0;
    let mut Mh_AN1: ::core::ffi::c_int = 0;
    let mut h_AN2: ::core::ffi::c_int = 0;
    let mut Gh_AN1: ::core::ffi::c_int = 0;
    let mut Gh_AN2: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut rl1: ::core::ffi::c_int = 0;
    let mut rl2: ::core::ffi::c_int = 0;
    let mut rl: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut ct_on: ::core::ffi::c_int = 0;
    let mut Msize2_max: ::core::ffi::c_int = 0;
    static mut TZ: ::core::ffi::c_double = 0.;
    let mut My_TZ: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut srt: ::core::ffi::c_double = 0.;
    let mut sum00: ::core::ffi::c_double = 0.;
    let mut sum10: ::core::ffi::c_double = 0.;
    let mut sum20: ::core::ffi::c_double = 0.;
    let mut sum30: ::core::ffi::c_double = 0.;
    let mut sum01: ::core::ffi::c_double = 0.;
    let mut sum11: ::core::ffi::c_double = 0.;
    let mut sum21: ::core::ffi::c_double = 0.;
    let mut sum31: ::core::ffi::c_double = 0.;
    let mut sum02: ::core::ffi::c_double = 0.;
    let mut sum12: ::core::ffi::c_double = 0.;
    let mut sum22: ::core::ffi::c_double = 0.;
    let mut sum32: ::core::ffi::c_double = 0.;
    let mut sum03: ::core::ffi::c_double = 0.;
    let mut sum13: ::core::ffi::c_double = 0.;
    let mut sum23: ::core::ffi::c_double = 0.;
    let mut sum33: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut b2: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut Sx: ::core::ffi::c_double = 0.;
    let mut Dx: ::core::ffi::c_double = 0.;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut emin: ::core::ffi::c_double = 0.;
    let mut emax: ::core::ffi::c_double = 0.;
    let mut de: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;
    let mut Stime2: ::core::ffi::c_double = 0.;
    let mut Etime2: ::core::ffi::c_double = 0.;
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
    let mut Erange: ::core::ffi::c_double = 0.;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut max_x: ::core::ffi::c_double = 30.0f64;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut spetrum_radius: ::core::ffi::c_double = 0.;
    let mut EVal: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Residues: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut PDOS_DC: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize4: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize5: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut LO_TC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut HO_TC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    printf(
        b"ABC1 myid=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
        myid,
    );
    dtime(&raw mut TStime);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_84690: {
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
        }
    }
    Msize = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize4 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Msize2_max = 0 as ::core::ffi::c_int;
    'port_c_scope_47710: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_84536: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_84539: {
                        *Msize.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_84540: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        NUM = 0 as ::core::ffi::c_int;
                        'port_c_scope_84543: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_84556: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    NUM += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                        *Msize.offset(Mc_AN as isize) = NUM;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_47711: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_84408: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_84432: {
                        *Msize2.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_84433: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        NUM = 0 as ::core::ffi::c_int;
                        'port_c_scope_84436: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_84450: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    NUM += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                        *Msize2.offset(Mc_AN as isize) = NUM;
                    }
                }
                if Msize2_max < *Msize2.offset(Mc_AN as isize) {
                    Msize2_max = *Msize2.offset(Mc_AN as isize) + 4 as ::core::ffi::c_int;
                }
            }
            Mc_AN += 1;
        }
    }
    *Msize3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    *Msize4.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    'port_c_scope_47714: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_84316: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                ct_on = *CGlobals::Spe_Total_CNO.offset(wan as isize);
                *Msize3.offset(Mc_AN as isize) = *CGlobals::rlmax_EC.offset(Mc_AN as isize)
                    * *CGlobals::EKC_core_size.offset(Mc_AN as isize);
                *Msize4.offset(Mc_AN as isize) = *CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                    * *CGlobals::EKC_core_size.offset(Mc_AN as isize);
            }
            Mc_AN += 1;
        }
    }
    m_size = 0 as ::core::ffi::c_int;
    EVal = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_47717: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_84219: {
                let fresh32 = &raw mut *EVal.offset(spin as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_84221: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_84225: {
                            n2 = *Msize3.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int;
                            m_size += n2;
                            let fresh33 =
                                &raw mut *(*EVal.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh33 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_84197: {
            PrintMemory(
                b"Krylov: EVal\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_84157: {
            'port_c_scope_84158: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_84162: {
                        printf(
                            b"<Krylov> myid=%4d Mc_AN=%4d Gc_AN=%4d Msize=%4d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid,
                            Mc_AN,
                            *CGlobals::M2G.offset(Mc_AN as isize),
                            *Msize.offset(Mc_AN as isize),
                        );
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    m_size = 0 as ::core::ffi::c_int;
    PDOS_DC = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_47722: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_84062: {
                let fresh34 = &raw mut *PDOS_DC.offset(spin as isize);
                *fresh34 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_84064: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_84068: {
                            n2 = *Msize3.offset(Mc_AN as isize) + 4 as ::core::ffi::c_int;
                            m_size += n2;
                            let fresh35 =
                                &raw mut *(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh35 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_84039: {
            PrintMemory(
                b"Krylov: PDOS_DC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    }
    LO_TC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_47725: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_83993: {
                let fresh36 = &raw mut *LO_TC.offset(spin as isize);
                *fresh36 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            spin += 1;
        }
    }
    HO_TC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_47727: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_83945: {
                let fresh37 = &raw mut *HO_TC.offset(spin as isize);
                *fresh37 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            spin += 1;
        }
    }
    Residues = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_47729: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_83687: {
                let fresh38 = &raw mut *Residues.offset(spin as isize);
                *fresh38 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_83689: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_83693: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_83847: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_83848: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                            }
                            let fresh39 =
                                &raw mut *(*Residues.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh39 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_83696: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_83700: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_83768: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_83769: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        let fresh40 = &raw mut *(*(*Residues
                                            .offset(spin as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh40 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(tno1 as size_t),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_83703: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_83707: {
                                                    let fresh41 = &raw mut *(*(*(*Residues
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh41 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno2 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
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
    'port_c_scope_47730: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_83648: {
                let fresh42 = &raw mut *(*(*(*(*Residues.offset(spin as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
                *fresh42 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    'port_c_scope_47731: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_83474: {
                'port_c_scope_83475: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_83479: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_83483: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_83487: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_83491: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_83495: {
                                                    'port_c_scope_83496: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_83500: {
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = 0.0f64;
                                                                *(*(*(*(*EDM
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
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
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_83106: {
            'port_c_scope_83107: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_83111: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_83116: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_83221: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_83232: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= CGlobals::SpinP_switch {
                                                'port_c_scope_83268: {
                                                    'port_c_scope_83269: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                            + *CGlobals::S_Snd_Num
                                                                .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_83273: {
                                                                Mc_AN = *(*CGlobals::Snd_MAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Gc_AN = *(*CGlobals::Snd_GAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_83278: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_83282: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            size1 += tno1 * tno2;
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                        *CGlobals::Snd_HFS_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_83222: {
                                        *CGlobals::Snd_HFS_Size.offset(IDS as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_83163: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *CGlobals::Rcv_HFS_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_83164: {
                                        *CGlobals::Rcv_HFS_Size.offset(IDR as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        } else {
                            'port_c_scope_83117: {
                                *CGlobals::Snd_HFS_Size.offset(IDS as isize) =
                                    0 as ::core::ffi::c_int;
                                *CGlobals::Rcv_HFS_Size.offset(IDR as isize) =
                                    0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    max_size1 = 0 as ::core::ffi::c_int;
    max_size2 = 0 as ::core::ffi::c_int;
    'port_c_scope_47736: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_83050: {
                size1 = *CGlobals::Snd_HFS_Size.offset(ID as isize);
                if max_size1 < size1 {
                    max_size1 = size1;
                }
                size2 = *CGlobals::Rcv_HFS_Size.offset(ID as isize);
                if max_size2 < size2 {
                    max_size2 = size2;
                }
            }
            ID += 1;
        }
    }
    tmp_array = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(max_size1 as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_array2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(max_size2 as size_t),
    ) as *mut ::core::ffi::c_double;
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_47740: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_82459: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_82464: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_82740: {
                                size1 = *CGlobals::Snd_HFS_Size.offset(IDS as isize);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_82743: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_82774: {
                                            'port_c_scope_82775: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_82779: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_82784: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_82788: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_82792: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_82796: {
                                                                                'port_c_scope_82797: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_82801: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*Hks
                                                                                                .offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    MPI_DOUBLE,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_82494: {
                                size2 = *CGlobals::Rcv_HFS_Size.offset(IDR as isize);
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    MPI_DOUBLE,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_82498: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_82502: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_82504: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_82508: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_82513: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_82517: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_82521: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_82525: {
                                                                                'port_c_scope_82526: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_82530: {
                                                                                            *(*(*(*(*Hks.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_82469: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_81891: {
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_81893: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_81897: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_81902: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_82178: {
                                        size1 = *CGlobals::Snd_HFS_Size.offset(IDS as isize)
                                            / (1 as ::core::ffi::c_int + CGlobals::SpinP_switch);
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_82181: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_82213: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_82218: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_82222: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_82226: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_82230: {
                                                                            'port_c_scope_82231: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_82235: {
                                                                                        *tmp_array.offset(num as isize) = *(*(*(*OLP0
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                        MPI_Isend(
                                            tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size1,
                                            MPI_DOUBLE,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_81935: {
                                        size2 = *CGlobals::Rcv_HFS_Size.offset(IDR as isize)
                                            / (1 as ::core::ffi::c_int + CGlobals::SpinP_switch);
                                        MPI_Recv(
                                            tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size2,
                                            MPI_DOUBLE,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_81940: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                            {
                                                'port_c_scope_81944: {
                                                    Mc_AN += 1;
                                                    Gc_AN = *(*CGlobals::Rcv_GAN
                                                        .offset(IDR as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_81949: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_81953: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_81957: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_81961: {
                                                                            'port_c_scope_81962: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_81966: {
                                                                                        *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_81907: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                    }
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    free(tmp_array as *mut ::core::ffi::c_void);
    free(tmp_array2 as *mut ::core::ffi::c_void);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_81859: {
            dtime(&raw mut Etime1);
            time1 = Etime1 - Stime1;
        }
    }
    if sqrt(fabs(CGlobals::NormRD[0 as ::core::ffi::c_int as usize]))
        < 0.2f64 + 0.10f64 * CGlobals::atomnum as ::core::ffi::c_double
        && recalc_firsttime != 0
    {
        'port_c_scope_81822: {
            recalc_flag = 1 as ::core::ffi::c_int;
            recalc_firsttime = 0 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_81823: {
            recalc_flag = 0 as ::core::ffi::c_int;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        recalc_firsttime = 1 as ::core::ffi::c_int;
    }
    if error_check == 1 as ::core::ffi::c_int {
        'port_c_scope_81798: {
            printf(
                b"SCF_iter=%2d recalc_firsttime=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                SCF_iter,
                recalc_firsttime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime2);
    }
    'port_c_scope_47749: {
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut wan: ::core::ffi::c_int = 0;
        let mut spin: ::core::ffi::c_int = 0;
        let mut ig: ::core::ffi::c_int = 0;
        let mut ian: ::core::ffi::c_int = 0;
        let mut ih: ::core::ffi::c_int = 0;
        let mut kl: ::core::ffi::c_int = 0;
        let mut jg: ::core::ffi::c_int = 0;
        let mut jan: ::core::ffi::c_int = 0;
        let mut Bnum: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        let mut rl: ::core::ffi::c_int = 0;
        let mut Anum: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut Gi: ::core::ffi::c_int = 0;
        let mut wanA: ::core::ffi::c_int = 0;
        let mut NUM: ::core::ffi::c_int = 0;
        let mut n2: ::core::ffi::c_int = 0;
        let mut csize: ::core::ffi::c_int = 0;
        let mut is: ::core::ffi::c_int = 0;
        let mut i2: ::core::ffi::c_int = 0;
        let mut i1: ::core::ffi::c_int = 0;
        let mut rl1: ::core::ffi::c_int = 0;
        let mut js: ::core::ffi::c_int = 0;
        let mut ip: ::core::ffi::c_int = 0;
        let mut po1: ::core::ffi::c_int = 0;
        let mut tno1: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut wanB: ::core::ffi::c_int = 0;
        let mut tno2: ::core::ffi::c_int = 0;
        let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut KU_d1: ::core::ffi::c_int = 0;
        let mut KU_d2: ::core::ffi::c_int = 0;
        let mut lda: ::core::ffi::c_int = 0;
        let mut ldb: ::core::ffi::c_int = 0;
        let mut ldc: ::core::ffi::c_int = 0;
        let mut M: ::core::ffi::c_int = 0;
        let mut N: ::core::ffi::c_int = 0;
        let mut K: ::core::ffi::c_int = 0;
        let mut alpha: ::core::ffi::c_double = 0.;
        let mut beta: ::core::ffi::c_double = 0.;
        let mut invS: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut LoS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut C: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut KU: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut H_DC: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut Krylov_U_OLP: *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
        let mut inv_RS: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut sum00: ::core::ffi::c_double = 0.;
        let mut sum10: ::core::ffi::c_double = 0.;
        let mut sum20: ::core::ffi::c_double = 0.;
        let mut sum30: ::core::ffi::c_double = 0.;
        let mut sum: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp2: ::core::ffi::c_double = 0.;
        let mut tmp3: ::core::ffi::c_double = 0.;
        let mut Erange: ::core::ffi::c_double = 0.;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut Stime1: ::core::ffi::c_double = 0.;
        let mut Etime1: ::core::ffi::c_double = 0.;
        let mut tmpvec0: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut tmpvec1: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut tmpvec2: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();

        OMPID = omp_get_thread_num();
        MP = malloc(
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t),
        ) as *mut ::core::ffi::c_int;
        tmpvec0 = malloc(
            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                .wrapping_mul(CGlobals::EKC_core_size_max as size_t),
        ) as *mut *mut ::core::ffi::c_double;
        'port_c_scope_50569: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::EKC_core_size_max {
                'port_c_scope_81704: {
                    let fresh43 = &raw mut *tmpvec0.offset(i as isize);
                    *fresh43 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(Msize2_max as size_t),
                    ) as *mut ::core::ffi::c_double;
                }
                i += 1;
            }
        }
        tmpvec1 = malloc(
            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                .wrapping_mul(CGlobals::EKC_core_size_max as size_t),
        ) as *mut *mut ::core::ffi::c_double;
        'port_c_scope_50571: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::EKC_core_size_max {
                'port_c_scope_81665: {
                    let fresh44 = &raw mut *tmpvec1.offset(i as isize);
                    *fresh44 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(Msize2_max as size_t),
                    ) as *mut ::core::ffi::c_double;
                }
                i += 1;
            }
        }
        tmpvec2 = malloc(
            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                .wrapping_mul(CGlobals::EKC_core_size_max as size_t),
        ) as *mut *mut ::core::ffi::c_double;
        'port_c_scope_50573: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::EKC_core_size_max {
                'port_c_scope_81626: {
                    let fresh45 = &raw mut *tmpvec2.offset(i as isize);
                    *fresh45 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(Msize2_max as size_t),
                    ) as *mut ::core::ffi::c_double;
                }
                i += 1;
            }
        }
        if firsttime != 0 && OMPID == 0 as ::core::ffi::c_int {
            'port_c_scope_81552: {
                PrintMemory(
                    b"Krylov: tmpvec0\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                        .wrapping_mul(CGlobals::EKC_core_size_max as usize)
                        .wrapping_mul(Msize2_max as usize)
                        as ::core::ffi::c_long,
                    NULL.cast::<::core::ffi::c_char>(),
                );
                PrintMemory(
                    b"Krylov: tmpvec1\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                        .wrapping_mul(CGlobals::EKC_core_size_max as usize)
                        .wrapping_mul(Msize2_max as usize)
                        as ::core::ffi::c_long,
                    NULL.cast::<::core::ffi::c_char>(),
                );
                PrintMemory(
                    b"Krylov: tmpvec2\0" as *const u8 as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char,
                    (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                        .wrapping_mul(CGlobals::EKC_core_size_max as usize)
                        .wrapping_mul(Msize2_max as usize)
                        as ::core::ffi::c_long,
                    NULL.cast::<::core::ffi::c_char>(),
                );
            }
        }
        'port_c_scope_50575: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_50684: {
                    dtime(&raw mut Stime_atom);
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    Anum = 1 as ::core::ffi::c_int;
                    'port_c_scope_50689: {
                        i = 0 as ::core::ffi::c_int;
                        while i
                            <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                        {
                            'port_c_scope_81456: {
                                *MP.offset(i as isize) = Anum;
                                Gi = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                                wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            }
                            i += 1;
                        }
                    }
                    NUM = Anum - 1 as ::core::ffi::c_int;
                    n2 = NUM + 40 as ::core::ffi::c_int;
                    if *Msize.offset(Mc_AN as isize) < *Msize3.offset(Mc_AN as isize) {
                        csize = *Msize3.offset(Mc_AN as isize) + 40 as ::core::ffi::c_int;
                    } else {
                        csize = *Msize.offset(Mc_AN as isize) + 40 as ::core::ffi::c_int;
                    }
                    KU_d1 = *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                        * *Msize2.offset(Mc_AN as isize);
                    KU_d2 = *Msize2.offset(Mc_AN as isize);
                    H_DC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(csize as size_t)
                            .wrapping_mul(csize as size_t),
                    ) as *mut ::core::ffi::c_double;
                    ko = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(csize as size_t),
                    ) as *mut ::core::ffi::c_double;
                    C = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(csize as size_t)
                            .wrapping_mul(csize as size_t),
                    ) as *mut ::core::ffi::c_double;
                    KU = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                (*Msize2.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int)
                                    as size_t,
                            )
                            .wrapping_mul(*Msize3.offset(Mc_AN as isize) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    if SCF_iter == 1 as ::core::ffi::c_int
                        && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                        && CGlobals::EKC_Exact_invS_flag == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_78288: {
                            LoS = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (*Msize2.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int)
                                            as size_t,
                                    )
                                    .wrapping_mul(
                                        (*Msize2.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                            invS = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (*Msize2.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_81155: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int {
                                    'port_c_scope_81205: {
                                        let fresh46 = &raw mut *invS.offset(i as isize);
                                        *fresh46 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*Msize2.offset(Mc_AN as isize)
                                                        + 3 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                            if measure_time == 1 as ::core::ffi::c_int {
                                dtime(&raw mut Stime1);
                            }
                            Inverse_S_by_Cholesky(Mc_AN, OLP0, invS, MP, NUM, LoS);
                            if measure_time == 1 as ::core::ffi::c_int {
                                'port_c_scope_81160: {
                                    dtime(&raw mut Etime1);
                                    time2 += Etime1 - Stime1;
                                }
                            }
                        }
                    } else if SCF_iter == 1 as ::core::ffi::c_int
                        && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                        && CGlobals::EKC_invS_flag == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_78291: {
                            Krylov_U_OLP = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        *CGlobals::rlmax_EC2.offset(Mc_AN as isize) as size_t
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_78293: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                                    'port_c_scope_81003: {
                                        let fresh47 = &raw mut *Krylov_U_OLP.offset(i as isize);
                                        *fresh47 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_81005: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *CGlobals::EKC_core_size
                                                .offset(Mc_AN as isize)
                                            {
                                                'port_c_scope_81009: {
                                                    let fresh48 = &raw mut *(*Krylov_U_OLP
                                                        .offset(i as isize))
                                                    .offset(j as isize);
                                                    *fresh48 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (*Msize2.offset(Mc_AN as isize)
                                                                        + 3 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_81011: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < *Msize2.offset(Mc_AN as isize)
                                                            + 3 as ::core::ffi::c_int
                                                        {
                                                            *(*(*Krylov_U_OLP
                                                                .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize) = 0.0f64;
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
                            inv_RS = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    )
                                    .wrapping_mul(
                                        *CGlobals::EKC_core_size.offset(Mc_AN as isize) as size_t
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_78295: {
                                i = 0 as ::core::ffi::c_int;
                                while i
                                    < (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                        + 1 as ::core::ffi::c_int)
                                        * *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                {
                                    'port_c_scope_80920: {
                                        let fresh49 = &raw mut *inv_RS.offset(i as isize);
                                        *fresh49 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                )
                                                .wrapping_mul(
                                                    *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                            if measure_time == 1 as ::core::ffi::c_int {
                                dtime(&raw mut Stime1);
                            }
                            Krylov_IOLP_trd(
                                Mc_AN,
                                OLP0,
                                Krylov_U_OLP,
                                inv_RS,
                                MP,
                                Msize2,
                                Msize4,
                                Msize2_max,
                                tmpvec0,
                                tmpvec1,
                            );
                            if measure_time == 1 as ::core::ffi::c_int {
                                'port_c_scope_78300: {
                                    dtime(&raw mut Etime1);
                                    time2 += Etime1 - Stime1;
                                }
                            }
                        }
                    }
                    'port_c_scope_50700: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= CGlobals::SpinP_switch {
                            'port_c_scope_50970: {
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                if SCF_iter == 1 as ::core::ffi::c_int
                                    && *Msize3.offset(Mc_AN as isize)
                                        < *Msize2.offset(Mc_AN as isize)
                                {
                                    'port_c_scope_58166: {
                                        Generate_pMatrix_trd(
                                            myid,
                                            spin,
                                            Mc_AN,
                                            Hks,
                                            OLP0,
                                            invS,
                                            CGlobals::Krylov_U,
                                            Krylov_U_OLP,
                                            inv_RS,
                                            MP,
                                            Msize,
                                            Msize2,
                                            Msize3,
                                            Msize4,
                                            Msize2_max,
                                            tmpvec0,
                                            tmpvec1,
                                            tmpvec2,
                                        );
                                    }
                                } else if SCF_iter == 1 as ::core::ffi::c_int {
                                    'port_c_scope_58169: {
                                        Generate_pMatrix2_trd(
                                            myid,
                                            spin,
                                            Mc_AN,
                                            Hks,
                                            OLP0,
                                            CGlobals::Krylov_U,
                                            MP,
                                            Msize,
                                            Msize2,
                                            Msize3,
                                            tmpvec1,
                                        );
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_58148: {
                                        dtime(&raw mut Etime1);
                                        time3 += Etime1 - Stime1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                if CGlobals::recalc_EM == 1 as ::core::ffi::c_int
                                    || SCF_iter <= 3 as ::core::ffi::c_int
                                    || recalc_flag == 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_52604: {
                                        Embedding_Matrix_trd(
                                            spin,
                                            Mc_AN,
                                            Hks,
                                            CGlobals::Krylov_U,
                                            CGlobals::EC_matrix,
                                            MP,
                                            Msize,
                                            Msize2,
                                            Msize3,
                                            tmpvec1,
                                            CGlobals::EKC_core_size_max,
                                            Msize2_max,
                                        );
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_52586: {
                                        dtime(&raw mut Etime1);
                                        time4 += Etime1 - Stime1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                'port_c_scope_50978: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_52308: {
                                            ig = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(i as isize);
                                            ian = *CGlobals::Spe_Total_CNO
                                                .offset(*CGlobals::WhatSpecies.offset(ig as isize)
                                                    as isize);
                                            Anum = *MP.offset(i as isize) - 1 as ::core::ffi::c_int;
                                            ih = *CGlobals::S_G2M.offset(ig as isize);
                                            'port_c_scope_52313: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                    'port_c_scope_52317: {
                                                        kl = *(*(*CGlobals::RMI1
                                                            .offset(Mc_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                        jg = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(j as isize);
                                                        jan = *CGlobals::Spe_Total_CNO.offset(
                                                            *CGlobals::WhatSpecies
                                                                .offset(jg as isize)
                                                                as isize,
                                                        );
                                                        Bnum = *MP.offset(j as isize)
                                                            - 1 as ::core::ffi::c_int;
                                                        if 0 as ::core::ffi::c_int <= kl {
                                                            'port_c_scope_52324: {
                                                                'port_c_scope_52381: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < ian {
                                                                        'port_c_scope_52385: {
                                                                            'port_c_scope_52386: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < jan {
                                                                                    'port_c_scope_52390: {
                                                                                        *H_DC
                                                                                            .offset(
                                                                                                ((Anum + m) * *Msize.offset(Mc_AN as isize) + Bnum
                                                                                                    + n) as isize,
                                                                                            ) = *(*(*(*(*Hks.offset(spin as isize))
                                                                                            .offset(ih as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize);
                                                                                    }
                                                                                    n += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'port_c_scope_52325: {
                                                                'port_c_scope_52326: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < ian {
                                                                        'port_c_scope_52330: {
                                                                            'port_c_scope_52331: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < jan {
                                                                                    'port_c_scope_52335: {
                                                                                        *H_DC
                                                                                            .offset(
                                                                                                ((Anum + m) * *Msize.offset(Mc_AN as isize) + Bnum
                                                                                                    + n) as isize,
                                                                                            ) = 0.0f64;
                                                                                    }
                                                                                    n += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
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
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_52288: {
                                        dtime(&raw mut Etime1);
                                        time5 += Etime1 - Stime1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                'port_c_scope_50981: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *Msize.offset(Mc_AN as isize) {
                                        'port_c_scope_52205: {
                                            'port_c_scope_52206: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *Msize3.offset(Mc_AN as isize) {
                                                    'port_c_scope_52210: {
                                                        *KU.offset(
                                                            (j * *Msize.offset(Mc_AN as isize) + i)
                                                                as isize,
                                                        ) = *(*(*CGlobals::Krylov_U
                                                            .offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(
                                                            (j * *Msize2.offset(Mc_AN as isize)
                                                                + i
                                                                + 1 as ::core::ffi::c_int)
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
                                alpha = 1.0f64;
                                beta = 0.0f64;
                                M = *Msize.offset(Mc_AN as isize);
                                N = *Msize3.offset(Mc_AN as isize);
                                K = *Msize.offset(Mc_AN as isize);
                                lda = M;
                                ldb = K;
                                ldc = *Msize.offset(Mc_AN as isize);
                                dgemm_(
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut M,
                                    &raw mut N,
                                    &raw mut K,
                                    &raw mut alpha,
                                    H_DC,
                                    &raw mut lda,
                                    KU,
                                    &raw mut ldb,
                                    &raw mut beta,
                                    C,
                                    &raw mut ldc,
                                );
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_52108: {
                                        dtime(&raw mut Etime1);
                                        time6 += Etime1 - Stime1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                alpha = 1.0f64;
                                beta = 0.0f64;
                                M = *Msize3.offset(Mc_AN as isize);
                                N = *Msize3.offset(Mc_AN as isize);
                                K = *Msize.offset(Mc_AN as isize);
                                lda = K;
                                ldb = K;
                                ldc = *Msize3.offset(Mc_AN as isize);
                                dgemm_(
                                    b"T\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut M,
                                    &raw mut N,
                                    &raw mut K,
                                    &raw mut alpha,
                                    KU,
                                    &raw mut lda,
                                    C,
                                    &raw mut ldb,
                                    &raw mut beta,
                                    H_DC,
                                    &raw mut ldc,
                                );
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_52004: {
                                        dtime(&raw mut Etime1);
                                        time7 += Etime1 - Stime1;
                                    }
                                }
                                m = *(*(*CGlobals::Krylov_U.offset(spin as isize))
                                    .offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int;
                                'port_c_scope_51004: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < m {
                                        'port_c_scope_51959: {
                                            *H_DC.offset(
                                                (i * *Msize3.offset(Mc_AN as isize) + i) as isize,
                                            ) = 1.0e+3f64;
                                        }
                                        i += 1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                'port_c_scope_51006: {
                                    i = *Msize3.offset(Mc_AN as isize) - 1 as ::core::ffi::c_int;
                                    while 0 as ::core::ffi::c_int <= i {
                                        'port_c_scope_51849: {
                                            'port_c_scope_51850: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *Msize3.offset(Mc_AN as isize) {
                                                    'port_c_scope_51854: {
                                                        *H_DC.offset(
                                                            ((i + 1 as ::core::ffi::c_int)
                                                                * (*Msize3.offset(Mc_AN as isize)
                                                                    + 1 as ::core::ffi::c_int)
                                                                + (j + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = *H_DC.offset(
                                                            (i * *Msize3.offset(Mc_AN as isize) + j)
                                                                as isize,
                                                        ) + *(*(*(*CGlobals::EC_matrix
                                                            .offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(
                                                            (i + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(
                                                            (j + 1 as ::core::ffi::c_int) as isize,
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i -= 1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_51829: {
                                        dtime(&raw mut Etime1);
                                        time8 += Etime1 - Stime1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                Eigen_lapack2(
                                    H_DC,
                                    *Msize3.offset(Mc_AN as isize) + 1 as ::core::ffi::c_int,
                                    ko,
                                    *Msize3.offset(Mc_AN as isize),
                                    *Msize3.offset(Mc_AN as isize),
                                );
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_51775: {
                                        dtime(&raw mut Etime1);
                                        time9 += Etime1 - Stime1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                alpha = 1.0f64;
                                beta = 0.0f64;
                                M = *Msize3.offset(Mc_AN as isize);
                                N = *Msize.offset(Mc_AN as isize);
                                K = *Msize3.offset(Mc_AN as isize);
                                lda = K;
                                ldb = N;
                                ldc = *Msize3.offset(Mc_AN as isize);
                                dgemm_(
                                    b"T\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"T\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut M,
                                    &raw mut N,
                                    &raw mut K,
                                    &raw mut alpha,
                                    H_DC,
                                    &raw mut lda,
                                    KU,
                                    &raw mut ldb,
                                    &raw mut beta,
                                    C,
                                    &raw mut ldc,
                                );
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_51663: {
                                        dtime(&raw mut Etime1);
                                        time10 += Etime1 - Stime1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    dtime(&raw mut Stime1);
                                }
                                'port_c_scope_51023: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= *Msize3.offset(Mc_AN as isize) {
                                        'port_c_scope_51617: {
                                            *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset((i - 1 as ::core::ffi::c_int) as isize) =
                                                *ko.offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                                Erange = 0.367493245f64;
                                i = 0 as ::core::ffi::c_int;
                                ip = 0 as ::core::ffi::c_int;
                                po1 = 0 as ::core::ffi::c_int;
                                loop {
                                    'port_c_scope_51552: {
                                        if CGlobals::ChemP - Erange
                                            < *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(i as isize)
                                        {
                                            'port_c_scope_51572: {
                                                ip = i;
                                                po1 = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                        i += 1;
                                    }
                                    if !(po1 == 0 as ::core::ffi::c_int
                                        && i < *Msize3.offset(Mc_AN as isize))
                                    {
                                        break;
                                    }
                                }
                                *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize) = ip;
                                i = 0 as ::core::ffi::c_int;
                                ip = *Msize3.offset(Mc_AN as isize) - 1 as ::core::ffi::c_int;
                                po1 = 0 as ::core::ffi::c_int;
                                loop {
                                    'port_c_scope_51472: {
                                        if CGlobals::ChemP + Erange
                                            < *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(i as isize)
                                        {
                                            'port_c_scope_51493: {
                                                ip = i;
                                                po1 = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                        i += 1;
                                    }
                                    if !(po1 == 0 as ::core::ffi::c_int
                                        && i < *Msize3.offset(Mc_AN as isize))
                                    {
                                        break;
                                    }
                                }
                                *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) = ip;
                                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_51037: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tno1 {
                                        'port_c_scope_51062: {
                                            'port_c_scope_51063: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_51067: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        Bnum = *MP.offset(h_AN as isize)
                                                            - 1 as ::core::ffi::c_int;
                                                        'port_c_scope_51072: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno2 {
                                                                'port_c_scope_51076: {
                                                                    'port_c_scope_51077: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1
                                                                            < *(*LO_TC.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(Mc_AN as isize)
                                                                        {
                                                                            'port_c_scope_51249: {
                                                                                tmp1 = *C
                                                                                    .offset(
                                                                                        (i * *Msize3.offset(Mc_AN as isize) + i1) as isize,
                                                                                    )
                                                                                    * *C
                                                                                        .offset(
                                                                                            ((Bnum + j) * *Msize3.offset(Mc_AN as isize) + i1)
                                                                                                as isize,
                                                                                        );
                                                                                *(*(*(*(*CDM.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) += tmp1;
                                                                                *(*(*(*(*EDM.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    += tmp1
                                                                                        * *(*(*EVal.offset(spin as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(i1 as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    n2 = *(*HO_TC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize)
                                                                        - *(*LO_TC
                                                                            .offset(spin as isize))
                                                                        .offset(Mc_AN as isize)
                                                                        + 3 as ::core::ffi::c_int;
                                                                    let fresh50 = &raw mut *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                    *fresh50 = malloc(
                                                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                            .wrapping_mul(n2 as size_t),
                                                                    ) as *mut ::core::ffi::c_double;
                                                                    'port_c_scope_51080: {
                                                                        i1 = *(*LO_TC
                                                                            .offset(spin as isize))
                                                                        .offset(Mc_AN as isize);
                                                                        while i1
                                                                            <= *(*HO_TC.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(Mc_AN as isize)
                                                                        {
                                                                            'port_c_scope_51084: {
                                                                                *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(
                                                                                        (i1
                                                                                            - *(*LO_TC.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize)) as isize,
                                                                                    ) = *C
                                                                                    .offset(
                                                                                        (i * *Msize3.offset(Mc_AN as isize) + i1) as isize,
                                                                                    )
                                                                                    * *C
                                                                                        .offset(
                                                                                            ((Bnum + j) * *Msize3.offset(Mc_AN as isize) + i1)
                                                                                                as isize,
                                                                                        );
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                if measure_time == 1 as ::core::ffi::c_int {
                                    'port_c_scope_51040: {
                                        dtime(&raw mut Etime1);
                                        time11 += Etime1 - Stime1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    free(H_DC as *mut ::core::ffi::c_void);
                    free(ko as *mut ::core::ffi::c_void);
                    free(C as *mut ::core::ffi::c_void);
                    free(KU as *mut ::core::ffi::c_void);
                    if SCF_iter == 1 as ::core::ffi::c_int
                        && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                        && CGlobals::EKC_Exact_invS_flag == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_50728: {
                            free(LoS as *mut ::core::ffi::c_void);
                            'port_c_scope_50871: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int {
                                    'port_c_scope_50883: {
                                        free(*invS.offset(i as isize) as *mut ::core::ffi::c_void);
                                    }
                                    i += 1;
                                }
                            }
                            free(invS as *mut ::core::ffi::c_void);
                        }
                    } else if SCF_iter == 1 as ::core::ffi::c_int
                        && *Msize3.offset(Mc_AN as isize) < *Msize2.offset(Mc_AN as isize)
                        && CGlobals::EKC_invS_flag == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_50731: {
                            'port_c_scope_50732: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                                    'port_c_scope_50791: {
                                        'port_c_scope_50792: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *CGlobals::EKC_core_size
                                                .offset(Mc_AN as isize)
                                            {
                                                'port_c_scope_50807: {
                                                    free(
                                                        *(*Krylov_U_OLP.offset(i as isize))
                                                            .offset(j as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                j += 1;
                                            }
                                        }
                                        free(*Krylov_U_OLP.offset(i as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    i += 1;
                                }
                            }
                            free(Krylov_U_OLP as *mut ::core::ffi::c_void);
                            'port_c_scope_50734: {
                                i = 0 as ::core::ffi::c_int;
                                while i
                                    < (*CGlobals::rlmax_EC2.offset(Mc_AN as isize)
                                        + 1 as ::core::ffi::c_int)
                                        * *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                {
                                    'port_c_scope_50746: {
                                        free(*inv_RS.offset(i as isize) as *mut ::core::ffi::c_void);
                                    }
                                    i += 1;
                                }
                            }
                            free(inv_RS as *mut ::core::ffi::c_void);
                        }
                    }
                    dtime(&raw mut Etime_atom);
                    *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                }
                Mc_AN += 1;
            }
        }
        free(MP as *mut ::core::ffi::c_void);
        'port_c_scope_50577: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::EKC_core_size_max {
                'port_c_scope_50654: {
                    free(*tmpvec0.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(tmpvec0 as *mut ::core::ffi::c_void);
        'port_c_scope_50579: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::EKC_core_size_max {
                'port_c_scope_50624: {
                    free(*tmpvec1.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(tmpvec1 as *mut ::core::ffi::c_void);
        'port_c_scope_50581: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::EKC_core_size_max {
                'port_c_scope_50593: {
                    free(*tmpvec2.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(tmpvec2 as *mut ::core::ffi::c_void);
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_50521: {
            dtime(&raw mut Etime2);
            time16 = Etime2 - Stime2;
        }
    }
    if firsttime != 0 {
        'port_c_scope_50357: {
            Residues_size = 1 as ::core::ffi::c_int;
            'port_c_scope_50359: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_50381: {
                        'port_c_scope_50382: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_50386: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wan as isize);
                                    'port_c_scope_50390: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_50394: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                n2 = *(*HO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    - *(*LO_TC.offset(spin as isize))
                                                        .offset(Mc_AN as isize)
                                                    + 3 as ::core::ffi::c_int;
                                                Residues_size += tno1 * tno2 * n2;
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
            PrintMemory(
                b"Krylov: Residues\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Residues_size as usize) as ::core::ffi::c_long,
                NULL.cast::<::core::ffi::c_char>(),
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    'port_c_scope_47753: {
        'port_c_scope_49980: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_49984: {
                    dtime(&raw mut Stime_atom);
                    'port_c_scope_49986: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= CGlobals::SpinP_switch {
                            'port_c_scope_50008: {
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_50012: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1
                                        <= *Msize3.offset(Mc_AN as isize) + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_50270: {
                                            *(*(*PDOS_DC.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(i1 as isize) = 0.0f64;
                                        }
                                        i1 += 1;
                                    }
                                }
                                'port_c_scope_50013: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tno1 {
                                        'port_c_scope_50017: {
                                            'port_c_scope_50018: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_50022: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        'port_c_scope_50026: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno2 {
                                                                'port_c_scope_50030: {
                                                                    tmp1 = *(*(*(*OLP0
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    *(*(*PDOS_DC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) += tmp1
                                                                        * *(*(*(*(*CDM.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                    *(*(*PDOS_DC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) += tmp1
                                                                        * *(*(*(*(*EDM.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize);
                                                                    'port_c_scope_50034: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1
                                                                            < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                                                - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                                                + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_50038: {
                                                                                *(*(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                    .offset((i1 + 2 as ::core::ffi::c_int) as isize)
                                                                                    += *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(i1 as isize) * tmp1;
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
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
                    dtime(&raw mut Etime_atom);
                    *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                }
                Mc_AN += 1;
            }
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_49963: {
            dtime(&raw mut Etime1);
            time12 += Etime1 - Stime1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    My_TZ = 0.0f64;
    'port_c_scope_47757: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_49913: {
                Gc_AN = *CGlobals::M2G.offset(i as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                My_TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_TZ as *const ::core::ffi::c_void,
        &raw mut TZ as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    po = 0 as ::core::ffi::c_int;
    loopN = 0 as ::core::ffi::c_int;
    ChemP_MAX = 10.0f64;
    ChemP_MIN = -10.0f64;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spin_degeneracy = 2.0f64;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        spin_degeneracy = 1.0f64;
    }
    loop {
        'port_c_scope_49506: {
            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
            My_Num_State = 0.0f64;
            'port_c_scope_49520: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_49628: {
                        'port_c_scope_49629: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_49633: {
                                    dtime(&raw mut Stime_atom);
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    My_Num_State += spin_degeneracy
                                        * *(*(*PDOS_DC.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    'port_c_scope_49637: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *(*HO_TC.offset(spin as isize))
                                            .offset(Mc_AN as isize)
                                            - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_49659: {
                                                x = (*(*(*EVal.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(
                                                    (i + *(*LO_TC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                        as isize,
                                                ) - CGlobals::ChemP)
                                                    * CGlobals::Beta;
                                                if x <= -max_x {
                                                    x = -max_x;
                                                }
                                                if max_x <= x {
                                                    x = max_x;
                                                }
                                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                My_Num_State += spin_degeneracy
                                                    * FermiF
                                                    * *(*(*PDOS_DC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset((i + 2 as ::core::ffi::c_int) as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    dtime(&raw mut Etime_atom);
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                }
                                spin += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            MPI_Allreduce(
                &raw mut My_Num_State as *const ::core::ffi::c_void,
                &raw mut Num_State as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            Dnum = TZ - Num_State - CGlobals::system_charge;
            if 0.0f64 <= Dnum {
                ChemP_MIN = CGlobals::ChemP;
            } else {
                ChemP_MAX = CGlobals::ChemP;
            }
            if fabs(Dnum) < 1.0e-11f64 {
                po = 1 as ::core::ffi::c_int;
            }
            if myid == Host_ID && 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_49531: {
                    printf(
                        b"  ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0" as *const u8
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
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_49489: {
            dtime(&raw mut Etime1);
            time13 += Etime1 - Stime1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    My_Eele0[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_Eele0[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_47770: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_49233: {
                'port_c_scope_49234: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_49238: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            My_Eele0[spin as usize] += *(*(*PDOS_DC.offset(spin as isize))
                                .offset(Mc_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                            'port_c_scope_49242: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_49264: {
                                        x = (*(*(*EVal.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(
                                            (i + *(*LO_TC.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                                as isize,
                                        ) - CGlobals::ChemP)
                                            * CGlobals::Beta;
                                        if x <= -max_x {
                                            x = -max_x;
                                        }
                                        if max_x <= x {
                                            x = max_x;
                                        }
                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                        My_Eele0[spin as usize] += FermiF
                                            * *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(
                                                (i + *(*LO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    as isize,
                                            )
                                            * *(*(*PDOS_DC.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset((i + 2 as ::core::ffi::c_int) as isize);
                                    }
                                    i += 1;
                                }
                            }
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_47771: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_49179: {
                MPI_Barrier(CGlobals::mpi_comm_level1);
                MPI_Allreduce(
                    (&raw mut My_Eele0 as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    Eele0.offset(spin as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_49161: {
            *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                *Eele0.offset(0 as ::core::ffi::c_int as isize);
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_49143: {
            dtime(&raw mut Etime1);
            time14 += Etime1 - Stime1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    'port_c_scope_47775: {
        'port_c_scope_48759: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_48763: {
                    'port_c_scope_48764: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= CGlobals::SpinP_switch {
                            'port_c_scope_48768: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_48773: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1
                                        < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                            - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                            + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_48797: {
                                            x = (*(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(
                                                (i1 + *(*LO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    as isize,
                                            ) - CGlobals::ChemP)
                                                * CGlobals::Beta;
                                            if x <= -max_x {
                                                x = -max_x;
                                            }
                                            if max_x <= x {
                                                x = max_x;
                                            }
                                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                                            'port_c_scope_48802: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_48806: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        'port_c_scope_48810: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_48814: {
                                                                    'port_c_scope_48815: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_48819: {
                                                                                tmp1 = FermiF
                                                                                    * *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(i1 as isize);
                                                                                *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) += tmp1;
                                                                                *(*(*(*(*EDM.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    += tmp1
                                                                                        * *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                            .offset(
                                                                                                (i1
                                                                                                    + *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize))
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
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    Etime_atom - Stime_atom;
                            }
                            spin += 1;
                        }
                    }
                }
                Mc_AN += 1;
            }
        }
    }
    My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_47778: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_48565: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_48569: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_48573: {
                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize)).offset(j as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            'port_c_scope_48577: {
                                k = 0 as ::core::ffi::c_int;
                                while k < tnoA {
                                    'port_c_scope_48581: {
                                        'port_c_scope_48582: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l < tnoB {
                                                'port_c_scope_48586: {
                                                    'port_c_scope_48587: {
                                                        spin = 0 as ::core::ffi::c_int;
                                                        while spin <= CGlobals::SpinP_switch {
                                                            'port_c_scope_48591: {
                                                                My_Eele1[spin as usize] +=
                                                                    *(*(*(*(*CDM
                                                                        .offset(spin as isize))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                        * *(*(*(*(*Hks.offset(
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
    'port_c_scope_47780: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_48512: {
                MPI_Allreduce(
                    (&raw mut My_Eele1 as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    Eele1.offset(spin as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_48494: {
            *Eele1.offset(1 as ::core::ffi::c_int as isize) =
                *Eele1.offset(0 as ::core::ffi::c_int as isize);
        }
    }
    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
        'port_c_scope_48452: {
            printf(
                b"  Eele00=%15.12f Eele01=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Eele0.offset(0 as ::core::ffi::c_int as isize),
                *Eele0.offset(1 as ::core::ffi::c_int as isize),
            );
            printf(
                b"  Eele10=%15.12f Eele11=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Eele1.offset(0 as ::core::ffi::c_int as isize),
                *Eele1.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_48432: {
            dtime(&raw mut Etime1);
            time15 += Etime1 - Stime1;
        }
    }
    if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_48407: {
            Save_DOS_Col(Residues, OLP0, EVal, LO_TC, HO_TC);
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_48322: {
            printf(
                b"myid=%2d time1 =%5.3f time2 =%5.3f time3 =%5.3f time4 =%5.3f time5 =%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1,
                time2,
                time3,
                time4,
                time5,
            );
            printf(
                b"myid=%2d time6 =%5.3f time7 =%5.3f time8 =%5.3f time9 =%5.3f time10=%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time6,
                time7,
                time8,
                time9,
                time10,
            );
            printf(
                b"myid=%2d time11=%5.3f time12=%5.3f time13=%5.3f time14=%5.3f time15=%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time11,
                time12,
                time13,
                time14,
                time15,
            );
            printf(
                b"myid=%2d time16=%5.3f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time16,
            );
        }
    }
    free(Msize as *mut ::core::ffi::c_void);
    free(Msize2 as *mut ::core::ffi::c_void);
    free(Msize3 as *mut ::core::ffi::c_void);
    free(Msize4 as *mut ::core::ffi::c_void);
    'port_c_scope_47790: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_48270: {
                free(*LO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(LO_TC as *mut ::core::ffi::c_void);
    'port_c_scope_47792: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_48237: {
                free(*HO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(HO_TC as *mut ::core::ffi::c_void);
    'port_c_scope_47794: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_48179: {
                'port_c_scope_48180: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_48195: {
                            free(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*EVal.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EVal as *mut ::core::ffi::c_void);
    'port_c_scope_47796: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_47909: {
                'port_c_scope_47910: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_47925: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_48105: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_48106: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                            }
                            'port_c_scope_47927: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_47946: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_48049: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_48050: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        'port_c_scope_47948: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_47972: {
                                                    'port_c_scope_47973: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_48001: {
                                                                free(
                                                                    *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*Residues.offset(spin as isize))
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
                                            *(*(*Residues.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*Residues.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*Residues.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Residues as *mut ::core::ffi::c_void);
    'port_c_scope_47798: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_47849: {
                'port_c_scope_47850: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_47866: {
                            free(*(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*PDOS_DC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(PDOS_DC as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_47814: {
            printf(
                b"total time=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time0,
            );
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    return time0;
}

unsafe fn Port_Generate_pMatrix(
    Port_threaded: bool,
    (
        mut myid,
        mut spin,
        mut Mc_AN,
        Hks,
        OLP0,
        invS,
        Krylov_U,
        Krylov_U_OLP,
        inv_RS,
        MP,
        Msize,
        Msize2,
        Msize3,
        Msize4,
        Msize2_max,
        tmpvec0,
        mut tmpvec1,
        tmpvec2,
    ): (
        i32,
        i32,
        i32,
        *mut *mut *mut Port_products::Matrix,
        *mut *mut Port_products::Matrix,
        Port_products::Matrix,
        *mut Port_products::Matrix,
        *mut Port_products::Matrix,
        Port_products::Matrix,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        i32,
        Port_products::Matrix,
        Port_products::Matrix,
        Port_products::Matrix,
    ),
) {
    let (mut rl, mut rl0) = (0_i32, 0_i32);

    Port_indices!(i, j, n, Anum, Bnum, k, ian, ih, kl, jg, ig, jan, m, ZeroNum);
    let Port_orthonormalize = if Port_threaded {
        S_orthonormalize_vec_trd
    } else {
        S_orthonormalize_vec
    };
    Port_indices!(Gh_AN, wanB);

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
    let mut Stime1: ::core::ffi::c_double = 0.;
    let mut Etime1: ::core::ffi::c_double = 0.;

    let mut sum: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;

    let mut rcutA: ::core::ffi::c_double = 0.;
    let mut r0: ::core::ffi::c_double = 0.;

    let mut matRS0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut matRS1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();

    let (ct_AN, fan, san, can, wan, ct_on) = Port_products::neighbors(Mc_AN);
    rcutA = *CGlobals::Spe_Atom_Cut1.offset(wan as isize);
    let (csize, KU_d1, KU_d2, Utmp, U0) = Port_products::workspace(Mc_AN, Msize, Msize2, Msize3);
    let tmpmat0 = Port_products::square(Port_products::size(Mc_AN) + 4);
    let (FS, ko, iko) = Port_products::spectrum(Mc_AN, CGlobals::rlmax_EC);
    matRS0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (*CGlobals::EKC_core_size.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_27465: {
        i = 0 as ::core::ffi::c_int;
        while i < *CGlobals::EKC_core_size.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int {
            'port_c_scope_40017: {
                let fresh28 = &raw mut *matRS0.offset(i as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (*Msize4.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    matRS1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((*Msize4.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_27467: {
        i = 0 as ::core::ffi::c_int;
        while i < *Msize4.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int {
            'port_c_scope_39957: {
                let fresh29 = &raw mut *matRS1.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (*CGlobals::EKC_core_size.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int)
                            as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_39910: {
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
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    'port_c_scope_27470: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::EKC_core_size_max {
            'port_c_scope_39854: {
                'port_c_scope_39855: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Msize2_max {
                        'port_c_scope_39859: {
                            *(*tmpvec0.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*tmpvec1.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    r0 = 1.0e+10f64;
    'port_c_scope_27472: {
        k = 1 as ::core::ffi::c_int;
        while k <= *CGlobals::FNAN.offset(ct_AN as isize) {
            'port_c_scope_39786: {
                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize)).offset(k as isize);
                wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                if *(*CGlobals::Dis.offset(ct_AN as isize)).offset(k as isize) < r0 {
                    r0 = *(*CGlobals::Dis.offset(ct_AN as isize)).offset(k as isize);
                }
            }
            k += 1;
        }
    }
    m = 0 as ::core::ffi::c_int;
    'port_c_scope_27474: {
        k = 0 as ::core::ffi::c_int;
        while k <= *CGlobals::FNAN.offset(ct_AN as isize) {
            'port_c_scope_39673: {
                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize)).offset(k as isize);
                wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                if *(*CGlobals::Dis.offset(ct_AN as isize)).offset(k as isize)
                    < *CGlobals::scale_rc_EKC.offset(Mc_AN as isize) * r0
                {
                    'port_c_scope_39678: {
                        Anum = *MP.offset(k as isize) - 1 as ::core::ffi::c_int;
                        'port_c_scope_39680: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_CNO.offset(wanB as isize) {
                                'port_c_scope_39684: {
                                    *(*tmpvec0.offset(m as isize)).offset((Anum + i) as isize) =
                                        1.0f64;
                                    m += 1;
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            k += 1;
        }
    }
    Port_orthonormalize(
        Mc_AN, ct_on, tmpvec0, tmpvec1, OLP0, tmpmat0, ko, iko, MP, Msize2,
    );
    'port_c_scope_27476: {
        n = 0 as ::core::ffi::c_int;
        while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
            'port_c_scope_39593: {
                'port_c_scope_39594: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *Msize2.offset(Mc_AN as isize) {
                        'port_c_scope_39598: {
                            *(*(*U0.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize))
                                .offset(i as isize) =
                                *(*tmpvec0.offset(n as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
            }
            n += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_39573: {
            dtime(&raw mut Etime1);
            time1 = Etime1 - Stime1;
        }
    }
    'port_c_scope_27478: {
        rl = 0 as ::core::ffi::c_int;
        while rl < *CGlobals::rlmax_EC.offset(Mc_AN as isize) - 1 as ::core::ffi::c_int {
            'port_c_scope_32379: {
                Port_products::timed(&raw mut time2, || {
                    Port_products::patch(
                        Mc_AN,
                        ct_AN,
                        MP,
                        can,
                        Msize2,
                        None,
                        *Hks.offset(spin as isize),
                        Port_products::Input::Rows(tmpvec0),
                        tmpvec1,
                        None,
                    );
                });
                if CGlobals::EKC_Exact_invS_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_37049: {
                        Port_products::timed(&raw mut time3, || {
                            Port_products::inverse(Mc_AN, Msize2, invS, tmpvec1, tmpvec0);
                        });
                    }
                } else if CGlobals::EKC_invS_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_37052: {
                        'port_c_scope_37109: {
                            rl0 = 0 as ::core::ffi::c_int;
                            while rl0 < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                                'port_c_scope_37408: {
                                    'port_c_scope_37409: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                            'port_c_scope_37413: {
                                                'port_c_scope_37414: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < *CGlobals::EKC_core_size
                                                        .offset(Mc_AN as isize)
                                                    {
                                                        'port_c_scope_37418: {
                                                            sum = 0.0f64;
                                                            'port_c_scope_37420: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *Msize2
                                                                    .offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_37447: {
                                                                        sum += *(*(*Krylov_U_OLP
                                                                            .offset(rl0 as isize))
                                                                        .offset(n as isize))
                                                                        .offset(i as isize)
                                                                            * *(*tmpvec1.offset(
                                                                                m as isize,
                                                                            ))
                                                                            .offset(i as isize);
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            *(*matRS0.offset(m as isize)).offset(
                                                                (rl0 * *CGlobals::EKC_core_size
                                                                    .offset(Mc_AN as isize)
                                                                    + n)
                                                                    as isize,
                                                            ) = sum;
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                            }
                                            n += 1;
                                        }
                                    }
                                }
                                rl0 += 1;
                            }
                        }
                        'port_c_scope_37110: {
                            rl0 = 0 as ::core::ffi::c_int;
                            while rl0 < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                                'port_c_scope_37280: {
                                    'port_c_scope_37281: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                            'port_c_scope_37285: {
                                                'port_c_scope_37286: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < *CGlobals::EKC_core_size
                                                        .offset(Mc_AN as isize)
                                                    {
                                                        'port_c_scope_37290: {
                                                            sum = 0.0f64;
                                                            'port_c_scope_37292: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *Msize4
                                                                    .offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_37319: {
                                                                        sum += *(*inv_RS.offset(
                                                                            (rl0 * *CGlobals::EKC_core_size
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                )
                                                                                + n)
                                                                                as isize,
                                                                        ))
                                                                        .offset(i as isize)
                                                                            * *(*matRS0.offset(
                                                                                m as isize,
                                                                            ))
                                                                            .offset(i as isize);
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            *(*matRS1.offset(
                                                                (rl0 * *CGlobals::EKC_core_size
                                                                    .offset(Mc_AN as isize)
                                                                    + n)
                                                                    as isize,
                                                            ))
                                                            .offset(m as isize) = sum;
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                            }
                                            n += 1;
                                        }
                                    }
                                }
                                rl0 += 1;
                            }
                        }
                        'port_c_scope_37111: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                'port_c_scope_37235: {
                                    'port_c_scope_37236: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *Msize2.offset(Mc_AN as isize) {
                                            'port_c_scope_37240: {
                                                *(*tmpvec0.offset(n as isize)).offset(i as isize) =
                                                    0.0f64;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                n += 1;
                            }
                        }
                        'port_c_scope_37112: {
                            rl0 = 0 as ::core::ffi::c_int;
                            while rl0 < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                                'port_c_scope_37116: {
                                    'port_c_scope_37117: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                            'port_c_scope_37121: {
                                                'port_c_scope_37122: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < *CGlobals::EKC_core_size
                                                        .offset(Mc_AN as isize)
                                                    {
                                                        'port_c_scope_37126: {
                                                            tmp0 = *(*matRS1.offset(
                                                                (rl0 * *CGlobals::EKC_core_size
                                                                    .offset(Mc_AN as isize)
                                                                    + n)
                                                                    as isize,
                                                            ))
                                                            .offset(m as isize);
                                                            'port_c_scope_37128: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *Msize2
                                                                    .offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_37132: {
                                                                        *(*tmpvec0
                                                                            .offset(m as isize))
                                                                        .offset(i as isize) +=
                                                                            *(*(*Krylov_U_OLP
                                                                                .offset(
                                                                                    rl0 as isize,
                                                                                ))
                                                                            .offset(n as isize))
                                                                            .offset(i as isize)
                                                                                * tmp0;
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                            }
                                            n += 1;
                                        }
                                    }
                                }
                                rl0 += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_37053: {
                        'port_c_scope_37054: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                'port_c_scope_37058: {
                                    'port_c_scope_37059: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *Msize2.offset(Mc_AN as isize) {
                                            'port_c_scope_37063: {
                                                *(*tmpvec0.offset(n as isize)).offset(i as isize) =
                                                    *(*tmpvec1.offset(n as isize))
                                                        .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                n += 1;
                            }
                        }
                    }
                }
                Port_products::timed(&raw mut time4, || {
                    Port_products::patch(
                        Mc_AN,
                        ct_AN,
                        MP,
                        can,
                        Msize2,
                        None,
                        OLP0,
                        Port_products::Input::Rows(tmpvec0),
                        tmpvec2,
                        None,
                    );
                });
                if measure_time == 1 as ::core::ffi::c_int {
                    dtime(&raw mut Stime1);
                }
                'port_c_scope_32390: {
                    rl0 = 0 as ::core::ffi::c_int;
                    while rl0 <= rl {
                        'port_c_scope_34967: {
                            Port_products::project(
                                Mc_AN,
                                Msize2,
                                *U0.offset(rl0 as isize),
                                tmpvec2,
                                tmpmat0,
                                None,
                                false,
                            );
                            'port_c_scope_34970: {
                                n = 0 as ::core::ffi::c_int;
                                while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                    'port_c_scope_34974: {
                                        'port_c_scope_34975: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::EKC_core_size
                                                .offset(Mc_AN as isize)
                                            {
                                                'port_c_scope_34979: {
                                                    dum = *(*tmpmat0.offset(k as isize))
                                                        .offset(n as isize);
                                                    'port_c_scope_34981: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *Msize2.offset(Mc_AN as isize) {
                                                            *(*tmpvec0.offset(n as isize))
                                                                .offset(i as isize) -= *(*(*U0
                                                                .offset(rl0 as isize))
                                                            .offset(k as isize))
                                                            .offset(i as isize)
                                                                * dum;
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    n += 1;
                                }
                            }
                        }
                        rl0 += 1;
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    'port_c_scope_34947: {
                        dtime(&raw mut Etime1);
                        time5 += Etime1 - Stime1;
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    dtime(&raw mut Stime1);
                }
                Port_orthonormalize(
                    Mc_AN, ct_on, tmpvec0, tmpvec1, OLP0, tmpmat0, ko, iko, MP, Msize2,
                );
                'port_c_scope_32394: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_32417: {
                            'port_c_scope_32418: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_32422: {
                                        *(*(*U0.offset((rl + 1 as ::core::ffi::c_int) as isize))
                                            .offset(n as isize))
                                        .offset(i as isize) =
                                            *(*tmpvec0.offset(n as isize)).offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                if measure_time == 1 as ::core::ffi::c_int {
                    'port_c_scope_32397: {
                        dtime(&raw mut Etime1);
                        time6 += Etime1 - Stime1;
                    }
                }
            }
            rl += 1;
        }
    }
    Port_products::timed(&raw mut time7, || {
        Port_products::build_basis(
            Mc_AN,
            ct_AN,
            MP,
            can,
            Msize2,
            OLP0,
            U0,
            tmpvec1,
            FS,
            Port_threaded.then_some(Msize2_max),
        );
    });
    Port_products::timed(&raw mut time8, || {
        Port_products::solve_basis(Port_threaded, FS, ko, Mc_AN, Msize3);
    });
    ZeroNum = Port_products::scale_basis(Mc_AN, Msize3, spin, FS, ko, iko);
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime1);
    }
    if Port_threaded {
        Port_products::parallel_rotation(Mc_AN, Msize2, FS, U0);
    } else {
        Port_products::rotate_columns(Mc_AN, Msize2, Utmp, FS, U0);
    }
    *(*(*Krylov_U.offset(spin as isize)).offset(Mc_AN as isize))
        .offset(0 as ::core::ffi::c_int as isize) = ZeroNum as ::core::ffi::c_double;
    'port_c_scope_27493: {
        rl = 0 as ::core::ffi::c_int;
        while rl < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
            'port_c_scope_28352: {
                'port_c_scope_28353: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_28357: {
                            'port_c_scope_28358: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_28362: {
                                        *(*(*Krylov_U.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(
                                            (rl * KU_d1 + n * KU_d2 + i + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) = *(*(*U0.offset(rl as isize)).offset(n as isize))
                                            .offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
            }
            rl += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_28330: {
            dtime(&raw mut Etime1);
            time9 += Etime1 - Stime1;
        }
    }
    if error_check == 1 as ::core::ffi::c_int {
        'port_c_scope_27839: {
            'port_c_scope_27840: {
                rl = 0 as ::core::ffi::c_int;
                while rl < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
                    'port_c_scope_27844: {
                        'port_c_scope_27845: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                'port_c_scope_28273: {
                                    'port_c_scope_28274: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *Msize2.offset(Mc_AN as isize) {
                                            'port_c_scope_28278: {
                                                *(*tmpvec1.offset(n as isize)).offset(i as isize) =
                                                    0.0f64;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                n += 1;
                            }
                        }
                        'port_c_scope_27846: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= can {
                                'port_c_scope_28029: {
                                    ig = *(*CGlobals::natn.offset(ct_AN as isize))
                                        .offset(i as isize);
                                    ian =
                                        *CGlobals::Spe_Total_CNO.offset(
                                            *CGlobals::WhatSpecies.offset(ig as isize) as isize,
                                        );
                                    Anum = *MP.offset(i as isize) - 1 as ::core::ffi::c_int;
                                    ih = *CGlobals::S_G2M.offset(ig as isize);
                                    'port_c_scope_28034: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= can {
                                            'port_c_scope_28038: {
                                                kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize);
                                                jg = *(*CGlobals::natn.offset(ct_AN as isize))
                                                    .offset(j as isize);
                                                jan = *CGlobals::Spe_Total_CNO.offset(
                                                    *CGlobals::WhatSpecies.offset(jg as isize)
                                                        as isize,
                                                );
                                                Bnum = *MP.offset(j as isize)
                                                    - 1 as ::core::ffi::c_int;
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_28045: {
                                                        'port_c_scope_28046: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_28050: {
                                                                    'port_c_scope_28051: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < *CGlobals::EKC_core_size
                                                                            .offset(Mc_AN as isize)
                                                                        {
                                                                            'port_c_scope_28055: {
                                                                                sum = 0.0f64;
                                                                                'port_c_scope_28057: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < jan {
                                                                                        'port_c_scope_28078: {
                                                                                            sum
                                                                                                += *(*(*(*OLP0.offset(ih as isize)).offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(k as isize)
                                                                                                    * *(*(*U0.offset(rl as isize)).offset(n as isize))
                                                                                                        .offset((Bnum + k) as isize);
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*tmpvec1
                                                                                    .offset(
                                                                                        n as isize,
                                                                                    ))
                                                                                .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ) += sum;
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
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
                        'port_c_scope_27847: {
                            rl0 = 0 as ::core::ffi::c_int;
                            while rl0 < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
                                'port_c_scope_27851: {
                                    'port_c_scope_27852: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                            'port_c_scope_27856: {
                                                'port_c_scope_27857: {
                                                    n = 0 as ::core::ffi::c_int;
                                                    while n < *CGlobals::EKC_core_size
                                                        .offset(Mc_AN as isize)
                                                    {
                                                        'port_c_scope_27861: {
                                                            sum = 0.0f64;
                                                            'port_c_scope_27863: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *Msize2
                                                                    .offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_27946: {
                                                                        sum += *(*(*U0
                                                                            .offset(rl0 as isize))
                                                                        .offset(m as isize))
                                                                        .offset(i as isize)
                                                                            * *(*tmpvec1.offset(
                                                                                n as isize,
                                                                            ))
                                                                            .offset(i as isize);
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            if rl == rl0 && m == n {
                                                                'port_c_scope_27866: {
                                                                    if 1.0e-10f64
                                                                        < fabs(sum - 1.0f64)
                                                                    {
                                                                        'port_c_scope_27904: {
                                                                            printf(
                                                                                b"A spin=%2d Mc_AN=%2d rl=%2d rl0=%2d m=%2d n=%2d sum=%18.15f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                spin,
                                                                                Mc_AN,
                                                                                rl,
                                                                                rl0,
                                                                                m,
                                                                                n,
                                                                                sum,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            } else {
                                                                'port_c_scope_27867: {
                                                                    if 1.0e-10f64 < fabs(sum) {
                                                                        'port_c_scope_27870: {
                                                                            printf(
                                                                                b"B spin=%2d Mc_AN=%2d rl=%2d rl0=%2d m=%2d n=%2d sum=%18.15f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                spin,
                                                                                Mc_AN,
                                                                                rl,
                                                                                rl0,
                                                                                m,
                                                                                n,
                                                                                sum,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        n += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                }
                                rl0 += 1;
                            }
                        }
                    }
                    rl += 1;
                }
            }
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_27783: {
            printf(
                b"pMatrix myid=%2d time1 =%5.3f time2 =%5.3f time3 =%5.3f time4 =%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time1,
                time2,
                time3,
                time4,
            );
            printf(
                b"pMatrix myid=%2d time5 =%5.3f time6 =%5.3f time7 =%5.3f time8 =%5.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                myid,
                time5,
                time6,
                time7,
                time8,
            );
            printf(
                b"pMatrix myid=%2d time9 =%5.3f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time9,
            );
        }
    }
    Port_products::finish(Mc_AN, Utmp, U0);
    Port_products::free_matrix(tmpmat0, Port_products::size(Mc_AN) + 4);
    Port_products::free_spectrum(Mc_AN, CGlobals::rlmax_EC, FS, ko, iko);
    'port_c_scope_27507: {
        i = 0 as ::core::ffi::c_int;
        while i < *CGlobals::EKC_core_size.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int {
            'port_c_scope_27559: {
                free(*matRS0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(matRS0 as *mut ::core::ffi::c_void);
    'port_c_scope_27509: {
        i = 0 as ::core::ffi::c_int;
        while i < *Msize4.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int {
            'port_c_scope_27521: {
                free(*matRS1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(matRS1 as *mut ::core::ffi::c_void);
}

unsafe fn Port_Generate_pMatrix2(
    Port_threaded: bool,
    (myid, mut spin, mut Mc_AN, Hks, OLP0, Krylov_U, MP, Msize, Msize2, Msize3, tmpvec1): (
        i32,
        i32,
        i32,
        *mut *mut *mut Port_products::Matrix,
        *mut *mut Port_products::Matrix,
        *mut Port_products::Matrix,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        Port_products::Matrix,
    ),
) {
    let (mut rl, mut rl0) = (0_i32, 0_i32);

    Port_indices!(i, j, n, Anum, Bnum, k, ian, ih, kl, jg, ig, jan, m, m1, n1, ZeroNum);

    let mut sum: ::core::ffi::c_double = 0.;

    let (ct_AN, fan, san, can, wan, ct_on) = Port_products::neighbors(Mc_AN);
    let (csize, KU_d1, KU_d2, Utmp, U0) = Port_products::workspace(Mc_AN, Msize, Msize2, Msize3);
    let (FS, ko, iko) = Port_products::spectrum(Mc_AN, CGlobals::rlmax_EC);
    'port_c_scope_21945: {
        rl = 0 as ::core::ffi::c_int;
        while rl < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
            'port_c_scope_26849: {
                'port_c_scope_26850: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_26854: {
                            'port_c_scope_26855: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_26859: {
                                        *(*(*U0.offset(rl as isize)).offset(n as isize))
                                            .offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
            }
            rl += 1;
        }
    }
    i = 0 as ::core::ffi::c_int;
    'port_c_scope_21947: {
        rl = 0 as ::core::ffi::c_int;
        while rl < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
            'port_c_scope_26784: {
                'port_c_scope_26785: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_26789: {
                            if i < *Msize2.offset(Mc_AN as isize) {
                                *(*(*U0.offset(rl as isize)).offset(n as isize))
                                    .offset(i as isize) = 1.0f64;
                            }
                            i += 1;
                        }
                        n += 1;
                    }
                }
            }
            rl += 1;
        }
    }
    Port_products::build_basis(Mc_AN, ct_AN, MP, can, Msize2, OLP0, U0, tmpvec1, FS, None);
    Port_products::solve_basis(Port_threaded, FS, ko, Mc_AN, Msize3);
    ZeroNum = Port_products::scale_basis(Mc_AN, Msize3, spin, FS, ko, iko);
    if Port_threaded {
        Port_products::rotate_columns(Mc_AN, Msize2, Utmp, FS, U0);
    } else {
        'port_c_scope_21955: {
            i = 0 as ::core::ffi::c_int;
            while i < *Msize2.offset(Mc_AN as isize) {
                'port_c_scope_23953: {
                    'port_c_scope_23954: {
                        rl0 = 0 as ::core::ffi::c_int;
                        while rl0 < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
                            'port_c_scope_24017: {
                                'port_c_scope_24018: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                        'port_c_scope_24022: {
                                            m1 = rl0
                                                * *CGlobals::EKC_core_size.offset(Mc_AN as isize)
                                                + m
                                                + 1 as ::core::ffi::c_int;
                                            sum = 0.0f64;
                                            'port_c_scope_24025: {
                                                rl = 0 as ::core::ffi::c_int;
                                                while rl
                                                    < *CGlobals::rlmax_EC.offset(Mc_AN as isize)
                                                {
                                                    'port_c_scope_24042: {
                                                        n1 = rl
                                                            * *CGlobals::EKC_core_size
                                                                .offset(Mc_AN as isize)
                                                            + 1 as ::core::ffi::c_int;
                                                        'port_c_scope_24044: {
                                                            n = 0 as ::core::ffi::c_int;
                                                            while n < *CGlobals::EKC_core_size
                                                                .offset(Mc_AN as isize)
                                                            {
                                                                'port_c_scope_24048: {
                                                                    sum += *(*(*U0
                                                                        .offset(rl as isize))
                                                                    .offset(n as isize))
                                                                    .offset(i as isize)
                                                                        * *(*FS
                                                                            .offset(m1 as isize))
                                                                        .offset((n1 + n) as isize);
                                                                }
                                                                n += 1;
                                                            }
                                                        }
                                                    }
                                                    rl += 1;
                                                }
                                            }
                                            *(*Utmp.offset(rl0 as isize)).offset(m as isize) = sum;
                                        }
                                        m += 1;
                                    }
                                }
                            }
                            rl0 += 1;
                        }
                    }
                    'port_c_scope_23955: {
                        rl0 = 0 as ::core::ffi::c_int;
                        while rl0 < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
                            'port_c_scope_23959: {
                                'port_c_scope_23960: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                        'port_c_scope_23964: {
                                            *(*(*U0.offset(rl0 as isize)).offset(m as isize))
                                                .offset(i as isize) =
                                                *(*Utmp.offset(rl0 as isize)).offset(m as isize);
                                        }
                                        m += 1;
                                    }
                                }
                            }
                            rl0 += 1;
                        }
                    }
                }
                i += 1;
            }
        }
    }
    *(*(*Krylov_U.offset(spin as isize)).offset(Mc_AN as isize))
        .offset(0 as ::core::ffi::c_int as isize) = ZeroNum as ::core::ffi::c_double;
    'port_c_scope_21958: {
        rl = 0 as ::core::ffi::c_int;
        while rl < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
            'port_c_scope_22624: {
                'port_c_scope_22625: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_22629: {
                            'port_c_scope_22630: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_22634: {
                                        *(*(*Krylov_U.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(
                                            (rl * KU_d1 + n * KU_d2 + i + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) = *(*(*U0.offset(rl as isize)).offset(n as isize))
                                            .offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
            }
            rl += 1;
        }
    }
    if error_check == 1 as ::core::ffi::c_int {
        'port_c_scope_22129: {
            'port_c_scope_22130: {
                rl = 0 as ::core::ffi::c_int;
                while rl < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
                    'port_c_scope_22134: {
                        'port_c_scope_22135: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                'port_c_scope_22564: {
                                    'port_c_scope_22565: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *Msize2.offset(Mc_AN as isize) {
                                            'port_c_scope_22569: {
                                                *(*tmpvec1.offset(n as isize)).offset(i as isize) =
                                                    0.0f64;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                n += 1;
                            }
                        }
                        'port_c_scope_22136: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= can {
                                'port_c_scope_22320: {
                                    ig = *(*CGlobals::natn.offset(ct_AN as isize))
                                        .offset(i as isize);
                                    ian =
                                        *CGlobals::Spe_Total_CNO.offset(
                                            *CGlobals::WhatSpecies.offset(ig as isize) as isize,
                                        );
                                    Anum = *MP.offset(i as isize) - 1 as ::core::ffi::c_int;
                                    ih = *CGlobals::S_G2M.offset(ig as isize);
                                    'port_c_scope_22325: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= can {
                                            'port_c_scope_22329: {
                                                kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize);
                                                jg = *(*CGlobals::natn.offset(ct_AN as isize))
                                                    .offset(j as isize);
                                                jan = *CGlobals::Spe_Total_CNO.offset(
                                                    *CGlobals::WhatSpecies.offset(jg as isize)
                                                        as isize,
                                                );
                                                Bnum = *MP.offset(j as isize)
                                                    - 1 as ::core::ffi::c_int;
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_22336: {
                                                        'port_c_scope_22337: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_22341: {
                                                                    'port_c_scope_22342: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < *CGlobals::EKC_core_size
                                                                            .offset(Mc_AN as isize)
                                                                        {
                                                                            'port_c_scope_22346: {
                                                                                sum = 0.0f64;
                                                                                'port_c_scope_22348: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < jan {
                                                                                        'port_c_scope_22369: {
                                                                                            sum
                                                                                                += *(*(*(*OLP0.offset(ih as isize)).offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(k as isize)
                                                                                                    * *(*(*U0.offset(rl as isize)).offset(n as isize))
                                                                                                        .offset((Bnum + k) as isize);
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*tmpvec1
                                                                                    .offset(
                                                                                        n as isize,
                                                                                    ))
                                                                                .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ) += sum;
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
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
                        'port_c_scope_22137: {
                            rl0 = 0 as ::core::ffi::c_int;
                            while rl0 < *CGlobals::rlmax_EC.offset(Mc_AN as isize) {
                                'port_c_scope_22141: {
                                    'port_c_scope_22142: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                            'port_c_scope_22146: {
                                                'port_c_scope_22147: {
                                                    n = 0 as ::core::ffi::c_int;
                                                    while n < *CGlobals::EKC_core_size
                                                        .offset(Mc_AN as isize)
                                                    {
                                                        'port_c_scope_22151: {
                                                            sum = 0.0f64;
                                                            'port_c_scope_22153: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < *Msize2
                                                                    .offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_22237: {
                                                                        sum += *(*(*U0
                                                                            .offset(rl0 as isize))
                                                                        .offset(m as isize))
                                                                        .offset(i as isize)
                                                                            * *(*tmpvec1.offset(
                                                                                n as isize,
                                                                            ))
                                                                            .offset(i as isize);
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            if rl == rl0 && m == n {
                                                                'port_c_scope_22156: {
                                                                    if 1.0e-10f64
                                                                        < fabs(sum - 1.0f64)
                                                                    {
                                                                        'port_c_scope_22195: {
                                                                            printf(
                                                                                b"A spin=%2d Mc_AN=%2d rl=%2d rl0=%2d m=%2d n=%2d sum=%18.15f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                spin,
                                                                                Mc_AN,
                                                                                rl,
                                                                                rl0,
                                                                                m,
                                                                                n,
                                                                                sum,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            } else {
                                                                'port_c_scope_22157: {
                                                                    if 1.0e-10f64 < fabs(sum) {
                                                                        'port_c_scope_22160: {
                                                                            printf(
                                                                                b"B spin=%2d Mc_AN=%2d rl=%2d rl0=%2d m=%2d n=%2d sum=%18.15f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                spin,
                                                                                Mc_AN,
                                                                                rl,
                                                                                rl0,
                                                                                m,
                                                                                n,
                                                                                sum,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        n += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                }
                                rl0 += 1;
                            }
                        }
                    }
                    rl += 1;
                }
            }
        }
    }
    Port_products::finish(Mc_AN, Utmp, U0);
    Port_products::free_spectrum(Mc_AN, CGlobals::rlmax_EC, FS, ko, iko);
}

unsafe fn Port_Krylov_IOLP(
    Port_threaded: bool,
    (mut Mc_AN, OLP0, Krylov_U_OLP, inv_RS, MP, Msize2, Msize4, Msize2_max, tmpvec0, tmpvec1): (
        i32,
        *mut *mut Port_products::Matrix,
        *mut Port_products::Matrix,
        Port_products::Matrix,
        *mut i32,
        *mut i32,
        *mut i32,
        i32,
        Port_products::Matrix,
        Port_products::Matrix,
    ),
) {
    let mut rl: ::core::ffi::c_int = 0;

    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut rl0: ::core::ffi::c_int = 0;
    let mut ZeroNum: ::core::ffi::c_int = 0;
    let mut Neumann_series: ::core::ffi::c_int = 0;
    let mut ns: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;

    let mut rcutA: ::core::ffi::c_double = 0.;
    let mut r0: ::core::ffi::c_double = 0.;

    let (ct_AN, fan, san, can, wan, ct_on) = Port_products::neighbors(Mc_AN);
    rcutA = *CGlobals::Spe_Atom_Cut1.offset(wan as isize);
    let tmpmat0 = Port_products::square(Port_products::size(Mc_AN) + 4);
    let (FS, ko, iko) = Port_products::spectrum(Mc_AN, CGlobals::rlmax_EC2);
    'port_c_scope_40713: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::EKC_core_size_max {
            'port_c_scope_42830: {
                'port_c_scope_42831: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Msize2_max {
                        'port_c_scope_42835: {
                            *(*tmpvec0.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*tmpvec1.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    r0 = 1.0e+10f64;
    'port_c_scope_40715: {
        k = 1 as ::core::ffi::c_int;
        while k <= *CGlobals::FNAN.offset(ct_AN as isize) {
            'port_c_scope_42762: {
                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize)).offset(k as isize);
                wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                if *(*CGlobals::Dis.offset(ct_AN as isize)).offset(k as isize) < r0 {
                    r0 = *(*CGlobals::Dis.offset(ct_AN as isize)).offset(k as isize);
                }
            }
            k += 1;
        }
    }
    m = 0 as ::core::ffi::c_int;
    'port_c_scope_40717: {
        k = 0 as ::core::ffi::c_int;
        while k <= *CGlobals::FNAN.offset(ct_AN as isize) {
            'port_c_scope_42631: {
                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize)).offset(k as isize);
                wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                if *(*CGlobals::Dis.offset(ct_AN as isize)).offset(k as isize)
                    < *CGlobals::scale_rc_EKC.offset(Mc_AN as isize) * r0
                {
                    'port_c_scope_42636: {
                        Anum = *MP.offset(k as isize) - 1 as ::core::ffi::c_int;
                        'port_c_scope_42638: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_CNO.offset(wanB as isize) {
                                'port_c_scope_42642: {
                                    *(*tmpvec0.offset(m as isize)).offset((Anum + i) as isize) =
                                        1.0f64;
                                    *(*(*Krylov_U_OLP.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset((Anum + i) as isize) = 1.0f64;
                                    m += 1;
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_40718: {
        rl = 0 as ::core::ffi::c_int;
        while rl < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) - 1 as ::core::ffi::c_int {
            'port_c_scope_41658: {
                'port_c_scope_41659: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_42571: {
                            'port_c_scope_42572: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_42576: {
                                        *(*tmpvec1.offset(n as isize)).offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                'port_c_scope_41660: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= can {
                        'port_c_scope_42342: {
                            ig = *(*CGlobals::natn.offset(ct_AN as isize)).offset(i as isize);
                            ian = *CGlobals::Spe_Total_CNO
                                .offset(*CGlobals::WhatSpecies.offset(ig as isize) as isize);
                            Anum = *MP.offset(i as isize) - 1 as ::core::ffi::c_int;
                            ih = *CGlobals::S_G2M.offset(ig as isize);
                            'port_c_scope_42347: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= can {
                                    'port_c_scope_42351: {
                                        kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        jg = *(*CGlobals::natn.offset(ct_AN as isize))
                                            .offset(j as isize);
                                        jan =
                                            *CGlobals::Spe_Total_CNO
                                                .offset(*CGlobals::WhatSpecies.offset(jg as isize)
                                                    as isize);
                                        Bnum = *MP.offset(j as isize) - 1 as ::core::ffi::c_int;
                                        if 0 as ::core::ffi::c_int <= kl {
                                            'port_c_scope_42358: {
                                                'port_c_scope_42359: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < ian {
                                                        'port_c_scope_42363: {
                                                            'port_c_scope_42364: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < *CGlobals::EKC_core_size
                                                                    .offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_42368: {
                                                                        sum = 0.0f64;
                                                                        'port_c_scope_42370: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k < jan {
                                                                                'port_c_scope_42390: {
                                                                                    sum
                                                                                        += *(*(*(*OLP0.offset(ih as isize)).offset(kl as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize)
                                                                                            * *(*tmpvec0.offset(n as isize))
                                                                                                .offset((Bnum + k) as isize);
                                                                                }
                                                                                k += 1;
                                                                            }
                                                                        }
                                                                        *(*tmpvec1
                                                                            .offset(n as isize))
                                                                        .offset(
                                                                            (Anum + m) as isize,
                                                                        ) += sum;
                                                                    }
                                                                    n += 1;
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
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
                'port_c_scope_41661: {
                    rl0 = 0 as ::core::ffi::c_int;
                    while rl0 <= rl {
                        'port_c_scope_42143: {
                            'port_c_scope_42144: {
                                m = 0 as ::core::ffi::c_int;
                                while m < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                    'port_c_scope_42239: {
                                        'port_c_scope_42240: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::EKC_core_size
                                                .offset(Mc_AN as isize)
                                            {
                                                'port_c_scope_42244: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_42246: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *Msize2.offset(Mc_AN as isize) {
                                                            'port_c_scope_42263: {
                                                                sum += *(*(*Krylov_U_OLP
                                                                    .offset(rl0 as isize))
                                                                .offset(m as isize))
                                                                .offset(i as isize)
                                                                    * *(*tmpvec1
                                                                        .offset(n as isize))
                                                                    .offset(i as isize);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    *(*tmpmat0.offset(m as isize))
                                                        .offset(n as isize) = sum;
                                                }
                                                n += 1;
                                            }
                                        }
                                    }
                                    m += 1;
                                }
                            }
                            'port_c_scope_42145: {
                                n = 0 as ::core::ffi::c_int;
                                while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                    'port_c_scope_42149: {
                                        'port_c_scope_42150: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::EKC_core_size
                                                .offset(Mc_AN as isize)
                                            {
                                                'port_c_scope_42154: {
                                                    dum = *(*tmpmat0.offset(k as isize))
                                                        .offset(n as isize);
                                                    'port_c_scope_42156: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *Msize2.offset(Mc_AN as isize) {
                                                            *(*tmpvec1.offset(n as isize))
                                                                .offset(i as isize) -=
                                                                *(*(*Krylov_U_OLP
                                                                    .offset(rl0 as isize))
                                                                .offset(k as isize))
                                                                .offset(i as isize)
                                                                    * dum;
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    n += 1;
                                }
                            }
                        }
                        rl0 += 1;
                    }
                }
                'port_c_scope_41662: {
                    m = 0 as ::core::ffi::c_int;
                    while m < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_42048: {
                            'port_c_scope_42049: {
                                n = 0 as ::core::ffi::c_int;
                                while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                    'port_c_scope_42053: {
                                        sum = 0.0f64;
                                        'port_c_scope_42055: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < *Msize2.offset(Mc_AN as isize) {
                                                'port_c_scope_42076: {
                                                    sum += *(*tmpvec1.offset(m as isize))
                                                        .offset(i as isize)
                                                        * *(*tmpvec1.offset(n as isize))
                                                            .offset(i as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        *(*tmpmat0
                                            .offset((m + 1 as ::core::ffi::c_int) as isize))
                                        .offset((n + 1 as ::core::ffi::c_int) as isize) = sum;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                ZeroNum = Port_products::solve_core(
                    Port_threaded,
                    Mc_AN,
                    tmpmat0,
                    ko,
                    iko,
                    cutoff_value,
                    (error_check == 1).then_some(rl),
                );
                if error_check == 1 as ::core::ffi::c_int {
                    'port_c_scope_41876: {
                        printf(
                            b"rl=%3d ZeroNum=%3d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            rl,
                            ZeroNum,
                        );
                    }
                }
                'port_c_scope_41667: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_41833: {
                            'port_c_scope_41834: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_41838: {
                                        *(*tmpvec0.offset(n as isize)).offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                'port_c_scope_41668: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_41733: {
                            'port_c_scope_41734: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                    'port_c_scope_41738: {
                                        dum = *(*tmpmat0
                                            .offset((k + 1 as ::core::ffi::c_int) as isize))
                                        .offset((n + 1 as ::core::ffi::c_int) as isize)
                                            * *iko.offset((n + 1 as ::core::ffi::c_int) as isize);
                                        'port_c_scope_41740: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < *Msize2.offset(Mc_AN as isize) {
                                                *(*tmpvec0.offset(n as isize))
                                                    .offset(i as isize) += *(*tmpvec1
                                                    .offset(k as isize))
                                                .offset(i as isize)
                                                    * dum;
                                                i += 1;
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                'port_c_scope_41669: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_41673: {
                            'port_c_scope_41674: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_41678: {
                                        *(*(*Krylov_U_OLP
                                            .offset((rl + 1 as ::core::ffi::c_int) as isize))
                                        .offset(n as isize))
                                        .offset(i as isize) =
                                            *(*tmpvec0.offset(n as isize)).offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
            }
            rl += 1;
        }
    }
    'port_c_scope_40719: {
        rl = 0 as ::core::ffi::c_int;
        while rl < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
            'port_c_scope_41173: {
                'port_c_scope_41174: {
                    n = 0 as ::core::ffi::c_int;
                    while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_41601: {
                            'port_c_scope_41602: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    'port_c_scope_41606: {
                                        *(*tmpvec1.offset(n as isize)).offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                'port_c_scope_41175: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= can {
                        'port_c_scope_41358: {
                            ig = *(*CGlobals::natn.offset(ct_AN as isize)).offset(i as isize);
                            ian = *CGlobals::Spe_Total_CNO
                                .offset(*CGlobals::WhatSpecies.offset(ig as isize) as isize);
                            Anum = *MP.offset(i as isize) - 1 as ::core::ffi::c_int;
                            ih = *CGlobals::S_G2M.offset(ig as isize);
                            'port_c_scope_41363: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= can {
                                    'port_c_scope_41367: {
                                        kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        jg = *(*CGlobals::natn.offset(ct_AN as isize))
                                            .offset(j as isize);
                                        jan =
                                            *CGlobals::Spe_Total_CNO
                                                .offset(*CGlobals::WhatSpecies.offset(jg as isize)
                                                    as isize);
                                        Bnum = *MP.offset(j as isize) - 1 as ::core::ffi::c_int;
                                        if 0 as ::core::ffi::c_int <= kl {
                                            'port_c_scope_41374: {
                                                'port_c_scope_41375: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < ian {
                                                        'port_c_scope_41379: {
                                                            'port_c_scope_41380: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < *CGlobals::EKC_core_size
                                                                    .offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_41384: {
                                                                        sum = 0.0f64;
                                                                        'port_c_scope_41386: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k < jan {
                                                                                'port_c_scope_41407: {
                                                                                    sum
                                                                                        += *(*(*(*OLP0.offset(ih as isize)).offset(kl as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize)
                                                                                            * *(*(*Krylov_U_OLP.offset(rl as isize)).offset(n as isize))
                                                                                                .offset((Bnum + k) as isize);
                                                                                }
                                                                                k += 1;
                                                                            }
                                                                        }
                                                                        *(*tmpvec1
                                                                            .offset(n as isize))
                                                                        .offset(
                                                                            (Anum + m) as isize,
                                                                        ) += sum;
                                                                    }
                                                                    n += 1;
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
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
                'port_c_scope_41176: {
                    rl0 = rl;
                    while rl0 < *CGlobals::rlmax_EC2.offset(Mc_AN as isize) {
                        'port_c_scope_41180: {
                            'port_c_scope_41181: {
                                m = 0 as ::core::ffi::c_int;
                                while m < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                                    'port_c_scope_41185: {
                                        'port_c_scope_41186: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::EKC_core_size
                                                .offset(Mc_AN as isize)
                                            {
                                                'port_c_scope_41190: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_41192: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *Msize2.offset(Mc_AN as isize) {
                                                            'port_c_scope_41274: {
                                                                sum += *(*(*Krylov_U_OLP
                                                                    .offset(rl0 as isize))
                                                                .offset(m as isize))
                                                                .offset(i as isize)
                                                                    * *(*tmpvec1
                                                                        .offset(n as isize))
                                                                    .offset(i as isize);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    *(*FS.offset(
                                                        (rl0 * *CGlobals::EKC_core_size
                                                            .offset(Mc_AN as isize)
                                                            + m
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ))
                                                    .offset(
                                                        (rl * *CGlobals::EKC_core_size
                                                            .offset(Mc_AN as isize)
                                                            + n
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = sum;
                                                    *(*FS.offset(
                                                        (rl * *CGlobals::EKC_core_size
                                                            .offset(Mc_AN as isize)
                                                            + n
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ))
                                                    .offset(
                                                        (rl0 * *CGlobals::EKC_core_size
                                                            .offset(Mc_AN as isize)
                                                            + m
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = sum;
                                                }
                                                n += 1;
                                            }
                                        }
                                    }
                                    m += 1;
                                }
                            }
                        }
                        rl0 += 1;
                    }
                }
            }
            rl += 1;
        }
    }
    Port_products::solve_basis(Port_threaded, FS, ko, Mc_AN, Msize4);
    ZeroNum = Port_products::weights(
        ko,
        iko,
        *Msize4.offset(Mc_AN as isize),
        cutoff_value,
        Port_products::Report::Basis(Mc_AN, None),
    );
    if error_check == 1 as ::core::ffi::c_int {
        'port_c_scope_41052: {
            printf(
                b"Mc_AN=%2d ZeroNum=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                Mc_AN,
                ZeroNum,
            );
        }
    }
    'port_c_scope_40724: {
        i = 1 as ::core::ffi::c_int;
        while i <= *Msize4.offset(Mc_AN as isize) {
            'port_c_scope_40950: {
                'port_c_scope_40951: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= *Msize4.offset(Mc_AN as isize) {
                        'port_c_scope_40955: {
                            sum = 0.0f64;
                            'port_c_scope_40957: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= *Msize4.offset(Mc_AN as isize) {
                                    'port_c_scope_40979: {
                                        sum += *(*FS.offset(i as isize)).offset(k as isize)
                                            * *iko.offset(k as isize)
                                            * *(*FS.offset(j as isize)).offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                            *(*inv_RS.offset((i - 1 as ::core::ffi::c_int) as isize))
                                .offset((j - 1 as ::core::ffi::c_int) as isize) = sum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_40725: {
        i = 1 as ::core::ffi::c_int;
        while i <= *Msize4.offset(Mc_AN as isize) {
            'port_c_scope_40831: {
                'port_c_scope_40832: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j <= *Msize4.offset(Mc_AN as isize) {
                        'port_c_scope_40836: {
                            tmp0 = *(*inv_RS.offset((i - 1 as ::core::ffi::c_int) as isize))
                                .offset((j - 1 as ::core::ffi::c_int) as isize);
                            tmp1 = *(*inv_RS.offset((j - 1 as ::core::ffi::c_int) as isize))
                                .offset((i - 1 as ::core::ffi::c_int) as isize);
                            tmp2 = 0.5f64 * (tmp0 + tmp1);
                            *(*inv_RS.offset((i - 1 as ::core::ffi::c_int) as isize))
                                .offset((j - 1 as ::core::ffi::c_int) as isize) = tmp2;
                            *(*inv_RS.offset((j - 1 as ::core::ffi::c_int) as isize))
                                .offset((i - 1 as ::core::ffi::c_int) as isize) = tmp2;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Port_products::free_matrix(tmpmat0, Port_products::size(Mc_AN) + 4);
    Port_products::free_spectrum(Mc_AN, CGlobals::rlmax_EC2, FS, ko, iko);
}

unsafe fn Port_S_orthonormalize_vec(
    Port_threaded: bool,
    (Mc_AN, ct_on, vec, workvec, OLP0, tmpmat0, ko, iko, MP, Msize2): (
        i32,
        i32,
        Port_products::Matrix,
        Port_products::Matrix,
        *mut *mut Port_products::Matrix,
        Port_products::Matrix,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut i32,
    ),
) {
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut can: ::core::ffi::c_int = 0;
    let mut san: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut ZeroNum: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;

    ct_AN = *CGlobals::M2G.offset(Mc_AN as isize);
    fan = *CGlobals::FNAN.offset(ct_AN as isize);
    san = *CGlobals::SNAN.offset(ct_AN as isize);
    can = fan + san;
    Port_products::patch(
        Mc_AN,
        ct_AN,
        MP,
        can,
        Msize2,
        None,
        OLP0,
        Port_products::Input::Rows(vec),
        workvec,
        None,
    );
    Port_products::project(Mc_AN, Msize2, vec, workvec, tmpmat0, Some((0, 0)), true);
    ZeroNum = Port_products::solve_core(Port_threaded, Mc_AN, tmpmat0, ko, iko, cutoff_value, None);
    'port_c_scope_32532: {
        n = 0 as ::core::ffi::c_int;
        while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
            'port_c_scope_32695: {
                'port_c_scope_32696: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *Msize2.offset(Mc_AN as isize) {
                        'port_c_scope_32700: {
                            *(*workvec.offset(n as isize)).offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            n += 1;
        }
    }
    'port_c_scope_32533: {
        n = 0 as ::core::ffi::c_int;
        while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
            'port_c_scope_32594: {
                'port_c_scope_32595: {
                    k = 0 as ::core::ffi::c_int;
                    while k < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
                        'port_c_scope_32599: {
                            dum = *(*tmpmat0.offset((k + 1 as ::core::ffi::c_int) as isize))
                                .offset((n + 1 as ::core::ffi::c_int) as isize)
                                * *iko.offset((n + 1 as ::core::ffi::c_int) as isize);
                            'port_c_scope_32601: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Msize2.offset(Mc_AN as isize) {
                                    *(*workvec.offset(n as isize)).offset(i as isize) +=
                                        *(*vec.offset(k as isize)).offset(i as isize) * dum;
                                    i += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
            }
            n += 1;
        }
    }
    'port_c_scope_32534: {
        n = 0 as ::core::ffi::c_int;
        while n < *CGlobals::EKC_core_size.offset(Mc_AN as isize) {
            'port_c_scope_32538: {
                'port_c_scope_32539: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *Msize2.offset(Mc_AN as isize) {
                        'port_c_scope_32543: {
                            *(*vec.offset(n as isize)).offset(i as isize) =
                                *(*workvec.offset(n as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
            }
            n += 1;
        }
    };
}

unsafe extern "C" fn Eigen_lapack_x(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n0: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut name: *mut ::core::ffi::c_char =
        b"Eigen_lapack\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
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
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-13f64;
    let mut M: INTEGER = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Z: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = n;
    let mut LWORK: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut IFAIL: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    Z = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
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
    'port_c_scope_61081: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_61321: {
                'port_c_scope_61322: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_61326: {
                            *A.offset((i * n as ::core::ffi::c_int + j) as isize) = *(*a
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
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
        ko,
        Z,
        &raw mut LDZ,
        WORK,
        &raw mut LWORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    if INFO == 0 as ::core::ffi::c_int {
        'port_c_scope_61135: {
            'port_c_scope_61136: {
                i = 0 as ::core::ffi::c_int;
                while i < EVmax {
                    'port_c_scope_61169: {
                        'port_c_scope_61170: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_61174: {
                                    *(*a.offset((j + 1 as ::core::ffi::c_int) as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                        *Z.offset((i * n as ::core::ffi::c_int + j) as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_61137: {
                i = EVmax;
                while i >= 1 as ::core::ffi::c_int {
                    'port_c_scope_61141: {
                        *ko.offset(i as isize) = *ko.offset((i - 1 as ::core::ffi::c_int) as isize);
                    }
                    i -= 1;
                }
            }
        }
    }
    if INFO != 0 as ::core::ffi::c_int {
        'port_c_scope_61130: {}
    }
    free(IFAIL as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(Z as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
    return INFO as ::core::ffi::c_int;
}
unsafe extern "C" fn Eigen_lapack_d(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n0: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    static mut name: *mut ::core::ffi::c_char =
        b"Eigen_lapack\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut n: INTEGER = n0 as INTEGER;
    let mut LDA: INTEGER = n;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-13f64;
    let mut M: INTEGER = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = n;
    let mut LWORK: INTEGER = 0;
    let mut LIWORK: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LWORK = 1 as INTEGER + 6 as INTEGER * n + 2 as INTEGER * n * n;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    LIWORK = 3 as INTEGER + 5 as INTEGER * n;
    IWORK = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(LIWORK as size_t))
        as *mut INTEGER;
    IL = 1 as ::core::ffi::c_int as INTEGER;
    IU = EVmax as INTEGER;
    'port_c_scope_61506: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_61690: {
                'port_c_scope_61691: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_61695: {
                            *A.offset((i * n as ::core::ffi::c_int + j) as isize) = *(*a
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dsyevd_(
        JOBZ,
        UPLO,
        &raw mut n,
        A,
        &raw mut LDA,
        ko,
        WORK,
        &raw mut LWORK,
        IWORK,
        &raw mut LIWORK,
        &raw mut INFO,
    );
    if INFO == 0 as ::core::ffi::c_int {
        'port_c_scope_61544: {
            'port_c_scope_61545: {
                i = 0 as ::core::ffi::c_int;
                while i < EVmax {
                    'port_c_scope_61578: {
                        'port_c_scope_61579: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_61583: {
                                    *(*a.offset((j + 1 as ::core::ffi::c_int) as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                        *A.offset((i * n as ::core::ffi::c_int + j) as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_61546: {
                i = EVmax;
                while i >= 1 as ::core::ffi::c_int {
                    'port_c_scope_61550: {
                        *ko.offset(i as isize) = *ko.offset((i - 1 as ::core::ffi::c_int) as isize);
                    }
                    i -= 1;
                }
            }
        }
    }
    if INFO != 0 as ::core::ffi::c_int {
        'port_c_scope_61539: {}
    }
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
    return INFO as ::core::ffi::c_int;
}
unsafe extern "C" fn Eigen_lapack_r(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n0: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    static mut name: *mut ::core::ffi::c_char =
        b"Eigen_lapack\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"I\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut n: INTEGER = n0 as INTEGER;
    let mut LDA: INTEGER = n;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-13f64;
    let mut M: INTEGER = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Z: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = n;
    let mut LWORK: INTEGER = 0;
    let mut LIWORK: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut ISUPPZ: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    Z = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LWORK = (n + 16 as INTEGER) * n;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    LIWORK = (n + 1 as INTEGER) * n;
    IWORK = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(LIWORK as size_t))
        as *mut INTEGER;
    ISUPPZ = malloc(
        (::core::mem::size_of::<INTEGER>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut INTEGER;
    IL = 1 as ::core::ffi::c_int as INTEGER;
    IU = EVmax as INTEGER;
    'port_c_scope_60616: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_60883: {
                'port_c_scope_60884: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_60888: {
                            *A.offset((i * n as ::core::ffi::c_int + j) as isize) = *(*a
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dsyevr_(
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
        ko,
        Z,
        &raw mut LDZ,
        ISUPPZ,
        WORK,
        &raw mut LWORK,
        IWORK,
        &raw mut LIWORK,
        &raw mut INFO,
    );
    if INFO == 0 as ::core::ffi::c_int {
        'port_c_scope_60693: {
            'port_c_scope_60694: {
                i = 0 as ::core::ffi::c_int;
                while i < EVmax {
                    'port_c_scope_60727: {
                        'port_c_scope_60728: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_60732: {
                                    *(*a.offset((j + 1 as ::core::ffi::c_int) as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                        *Z.offset((i * n as ::core::ffi::c_int + j) as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_60695: {
                i = EVmax;
                while i >= 1 as ::core::ffi::c_int {
                    'port_c_scope_60699: {
                        *ko.offset(i as isize) = *ko.offset((i - 1 as ::core::ffi::c_int) as isize);
                    }
                    i -= 1;
                }
            }
        }
    }
    if INFO != 0 as ::core::ffi::c_int {
        'port_c_scope_60665: {
            printf(
                b"\n%s: error in dsyevr_, info=%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
            MPI_Finalize();
            exit(10 as ::core::ffi::c_int);
        }
    }
    free(ISUPPZ as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(Z as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
    return INFO as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
use crate::openmx_common::CGlobals;
mod Port_mpi {
    use super::{ompi_predefined_datatype_t, ompi_predefined_op_t};
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;

        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;

        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
}

#[repr(C)]
pub struct ompi_request_t {
    _private: [u8; 0],
}

pub const YOUSO10: ::core::ffi::c_int = 500;

mod Port_products {
    include!("../port_krylov.rs");
}
