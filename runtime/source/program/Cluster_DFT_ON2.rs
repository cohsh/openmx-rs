// Original source: source/Cluster_DFT_ON2.c.
// /**********************************************************************
//   Cluster_DFT_ON2.c:
//
//      Cluster_DFT_ON2.c is a subroutine to perform cluster calculations
//      with an O(N^2~) method.
//
//   Log of Cluster_DFT_ON2.c:
//
//      11/Sep./2009  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Irecv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        request: *mut MPI_Request,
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
    fn MPI_Waitall(
        count: ::core::ffi::c_int,
        array_of_requests: *mut MPI_Request,
        array_of_statuses: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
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
    fn qsort_double(
        n: ::core::ffi::c_long,
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    );
    fn qsort_double3(
        n: ::core::ffi::c_long,
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_int,
        c: *mut ::core::ffi::c_int,
    );
    fn sgn(nu: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn Port_c(_: ::core::ffi::c_double, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_cadd(_: dcomplex, _: dcomplex) -> dcomplex;
    fn Port_cmul(_: dcomplex, _: dcomplex) -> dcomplex;
    fn Port_cneg(_: dcomplex) -> dcomplex;
    fn Port_crmul(_: dcomplex, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_crsub(_: dcomplex, _: ::core::ffi::c_double) -> dcomplex;
    fn Port_csub(_: dcomplex, _: dcomplex) -> dcomplex;
    fn Port_rcadd(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
    fn Port_rcmul(_: ::core::ffi::c_double, _: dcomplex) -> dcomplex;
    fn Lapack_LU_Zinverse(_: ::core::ffi::c_int, _: *mut dcomplex) -> ::core::ffi::c_int;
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
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct clists {
    pub a: ::core::ffi::c_long,
    pub b: dcomplex,
}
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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_ON2(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut time0: ::core::ffi::c_double = 0.;
    if (SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10898: {
            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_10943: {
                    time0 = Cluster_collinear_ON2_Iter(
                        SCF_iter,
                        SpinP_switch,
                        nh,
                        CntOLP,
                        CDM,
                        EDM,
                        Eele0,
                        Eele1,
                    );
                }
            } else if strcasecmp(mode, b"force\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_10946: {
                    time0 = Cluster_collinear_ON2_Force(
                        SCF_iter,
                        SpinP_switch,
                        nh,
                        CntOLP,
                        CDM,
                        EDM,
                        Eele0,
                        Eele1,
                    );
                }
            }
        }
    } else if (SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_10901: {
            printf(
                b"Spin-orbit coupling is not supported for collinear DFT calculations.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10904: {}
    }
    return time0;
}
unsafe extern "C" fn Nested_Dissection(
    mut free_flag: ::core::ffi::c_int,
    mut Nmat: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut Depth_Level: *mut ::core::ffi::c_int,
    mut Number_Division: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut nmin: ::core::ffi::c_int = 0;
    let mut nmax: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut FNAN_min: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut n0: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut nb: ::core::ffi::c_int = 0;
    let mut k0: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut GA: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut AN0: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut OGh_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut OG_min: ::core::ffi::c_int = 0;
    let mut OG_max: ::core::ffi::c_int = 0;
    let mut OG_max0: ::core::ffi::c_int = 0;
    let mut diff_n: ::core::ffi::c_int = 0;
    let mut nmin0: ::core::ffi::c_int = 0;
    let mut nmax0: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Latomnum: ::core::ffi::c_int = 0;
    let mut abc_n0: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_nb: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_n1: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_OG_max: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_OG_min: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_nmax: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_nmin: [::core::ffi::c_int; 4] = [0; 4];
    let mut OGmin: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut OGmax: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut G2OG: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut OG2G: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Cell_Gxyz2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut avsize_cluster: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mp: ::core::ffi::c_int = 0;
    let mut mpmax: ::core::ffi::c_int = 0;
    let mut nl: ::core::ffi::c_int = 0;
    let mut np: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut numb: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut Atom_Index_BC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Atom_SindB: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Atom_EindB: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Atom_SindC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Atom_EindC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut NN_natn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut NN_ncn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut NN_FNAN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    avsize_cluster = 20 as ::core::ffi::c_int;
    if avsize_cluster < CGlobals::atomnum {
        'port_c_scope_16636: {
            np = CGlobals::atomnum / avsize_cluster;
            nl = (log(np as ::core::ffi::c_double) / log(2.0f64)) as ::core::ffi::c_int;
            if nl < 0 as ::core::ffi::c_int {
                nl = 0 as ::core::ffi::c_int;
            }
        }
    } else {
        'port_c_scope_16637: {
            nl = 0 as ::core::ffi::c_int;
        }
    }
    mpmax = 1 as ::core::ffi::c_int;
    'port_c_scope_11488: {
        i = 0 as ::core::ffi::c_int;
        while i < nl {
            mpmax = 2 as ::core::ffi::c_int * mpmax;
            i += 1;
        }
    }
    if free_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16060: {
            'port_c_scope_16447: {
                n = 0 as ::core::ffi::c_int;
                while n < nl + 1 as ::core::ffi::c_int {
                    'port_c_scope_16588: {
                        free(*CGlobals::Index_BC.offset(n as isize) as *mut ::core::ffi::c_void);
                    }
                    n += 1;
                }
            }
            free(CGlobals::Index_BC as *mut ::core::ffi::c_void);
            'port_c_scope_16449: {
                n = 0 as ::core::ffi::c_int;
                while n < nl + 1 as ::core::ffi::c_int {
                    'port_c_scope_16556: {
                        free(*CGlobals::SindB.offset(n as isize) as *mut ::core::ffi::c_void);
                    }
                    n += 1;
                }
            }
            free(CGlobals::SindB as *mut ::core::ffi::c_void);
            'port_c_scope_16451: {
                n = 0 as ::core::ffi::c_int;
                while n < nl + 1 as ::core::ffi::c_int {
                    'port_c_scope_16524: {
                        free(*CGlobals::EindB.offset(n as isize) as *mut ::core::ffi::c_void);
                    }
                    n += 1;
                }
            }
            free(CGlobals::EindB as *mut ::core::ffi::c_void);
            'port_c_scope_16453: {
                n = 0 as ::core::ffi::c_int;
                while n < nl {
                    'port_c_scope_16495: {
                        free(*CGlobals::SindC.offset(n as isize) as *mut ::core::ffi::c_void);
                    }
                    n += 1;
                }
            }
            free(CGlobals::SindC as *mut ::core::ffi::c_void);
            'port_c_scope_16455: {
                n = 0 as ::core::ffi::c_int;
                while n < nl {
                    'port_c_scope_16466: {
                        free(*CGlobals::EindC.offset(n as isize) as *mut ::core::ffi::c_void);
                    }
                    n += 1;
                }
            }
            free(CGlobals::EindC as *mut ::core::ffi::c_void);
        }
    } else {
        'port_c_scope_16061: {
            CGlobals::Index_BC = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((nl + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_16063: {
                n = 0 as ::core::ffi::c_int;
                while n < nl + 1 as ::core::ffi::c_int {
                    'port_c_scope_16379: {
                        let fresh5 = &raw mut *CGlobals::Index_BC.offset(n as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(Nmat as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_16381: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Nmat {
                                'port_c_scope_16385: {
                                    *(*CGlobals::Index_BC.offset(n as isize)).offset(i as isize) =
                                        i;
                                }
                                i += 1;
                            }
                        }
                    }
                    n += 1;
                }
            }
            CGlobals::SindB = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((nl + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            mp = mpmax;
            'port_c_scope_16066: {
                n = 0 as ::core::ffi::c_int;
                while n < nl + 1 as ::core::ffi::c_int {
                    'port_c_scope_16302: {
                        let fresh6 = &raw mut *CGlobals::SindB.offset(n as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(mp as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_16304: {
                            m = 0 as ::core::ffi::c_int;
                            while m < mp {
                                *(*CGlobals::SindB.offset(n as isize)).offset(m as isize) =
                                    0 as ::core::ffi::c_int;
                                m += 1;
                            }
                        }
                        mp /= 2 as ::core::ffi::c_int;
                    }
                    n += 1;
                }
            }
            CGlobals::EindB = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((nl + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            mp = mpmax;
            'port_c_scope_16069: {
                n = 0 as ::core::ffi::c_int;
                while n < nl + 1 as ::core::ffi::c_int {
                    'port_c_scope_16225: {
                        let fresh7 = &raw mut *CGlobals::EindB.offset(n as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(mp as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_16227: {
                            m = 0 as ::core::ffi::c_int;
                            while m < mp {
                                *(*CGlobals::EindB.offset(n as isize)).offset(m as isize) =
                                    0 as ::core::ffi::c_int;
                                m += 1;
                            }
                        }
                        mp /= 2 as ::core::ffi::c_int;
                    }
                    n += 1;
                }
            }
            CGlobals::SindC = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(nl as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            mp = mpmax / 2 as ::core::ffi::c_int;
            'port_c_scope_16072: {
                n = 0 as ::core::ffi::c_int;
                while n < nl {
                    'port_c_scope_16152: {
                        let fresh8 = &raw mut *CGlobals::SindC.offset(n as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(mp as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_16154: {
                            m = 0 as ::core::ffi::c_int;
                            while m < mp {
                                *(*CGlobals::SindC.offset(n as isize)).offset(m as isize) =
                                    0 as ::core::ffi::c_int;
                                m += 1;
                            }
                        }
                        mp /= 2 as ::core::ffi::c_int;
                    }
                    n += 1;
                }
            }
            CGlobals::EindC = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(nl as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            mp = mpmax / 2 as ::core::ffi::c_int;
            'port_c_scope_16075: {
                n = 0 as ::core::ffi::c_int;
                while n < nl {
                    'port_c_scope_16079: {
                        let fresh9 = &raw mut *CGlobals::EindC.offset(n as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(mp as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_16081: {
                            m = 0 as ::core::ffi::c_int;
                            while m < mp {
                                *(*CGlobals::EindC.offset(n as isize)).offset(m as isize) =
                                    0 as ::core::ffi::c_int;
                                m += 1;
                            }
                        }
                        mp /= 2 as ::core::ffi::c_int;
                    }
                    n += 1;
                }
            }
        }
    }
    if free_flag == 1 as ::core::ffi::c_int {
        return;
    }
    Atom_Index_BC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((nl + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_11492: {
        n = 0 as ::core::ffi::c_int;
        while n < nl + 1 as ::core::ffi::c_int {
            'port_c_scope_15980: {
                let fresh10 = &raw mut *Atom_Index_BC.offset(n as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_15982: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                        'port_c_scope_15986: {
                            *(*Atom_Index_BC.offset(n as isize)).offset(i as isize) = i;
                        }
                        i += 1;
                    }
                }
            }
            n += 1;
        }
    }
    Atom_SindB = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((nl + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    mp = mpmax;
    'port_c_scope_11495: {
        n = 0 as ::core::ffi::c_int;
        while n < nl + 1 as ::core::ffi::c_int {
            'port_c_scope_15903: {
                let fresh11 = &raw mut *Atom_SindB.offset(n as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_15905: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        *(*Atom_SindB.offset(n as isize)).offset(m as isize) =
                            0 as ::core::ffi::c_int;
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    Atom_EindB = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((nl + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    mp = mpmax;
    'port_c_scope_11498: {
        n = 0 as ::core::ffi::c_int;
        while n < nl + 1 as ::core::ffi::c_int {
            'port_c_scope_15826: {
                let fresh12 = &raw mut *Atom_EindB.offset(n as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_15828: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        *(*Atom_EindB.offset(n as isize)).offset(m as isize) =
                            0 as ::core::ffi::c_int;
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    Atom_SindC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_11501: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_15753: {
                let fresh13 = &raw mut *Atom_SindC.offset(n as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_15755: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        *(*Atom_SindC.offset(n as isize)).offset(m as isize) =
                            0 as ::core::ffi::c_int;
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    Atom_EindC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_11504: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_15680: {
                let fresh14 = &raw mut *Atom_EindC.offset(n as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_15682: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        *(*Atom_EindC.offset(n as isize)).offset(m as isize) =
                            0 as ::core::ffi::c_int;
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    Cell_Gxyz2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11506: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_15640: {
                let fresh15 = &raw mut *Cell_Gxyz2.offset(k as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    OG2G = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_11508: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_15600: {
                let fresh16 = &raw mut *OG2G.offset(k as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            k += 1;
        }
    }
    G2OG = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_11510: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_15560: {
                let fresh17 = &raw mut *G2OG.offset(k as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            k += 1;
        }
    }
    OGmin = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    OGmax = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    NN_ncn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_11514: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_15481: {
                let fresh18 = &raw mut *NN_ncn.offset(ct_AN as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((CGlobals::Max_FSNAN as ::core::ffi::c_double * CGlobals::ScaleSize)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
            }
            ct_AN += 1;
        }
    }
    NN_natn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_11516: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_15430: {
                let fresh19 = &raw mut *NN_natn.offset(ct_AN as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        ((CGlobals::Max_FSNAN as ::core::ffi::c_double * CGlobals::ScaleSize)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
            }
            ct_AN += 1;
        }
    }
    NN_FNAN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    MP2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    *(*Atom_SindB.offset(nl as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*Atom_EindB.offset(nl as isize)).offset(0 as ::core::ffi::c_int as isize) = CGlobals::atomnum;
    mp = 1 as ::core::ffi::c_int;
    'port_c_scope_11522: {
        n = nl - 1 as ::core::ffi::c_int;
        while 0 as ::core::ffi::c_int <= n {
            'port_c_scope_12613: {
                'port_c_scope_12614: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_12622: {
                            'port_c_scope_12623: {
                                i = *(*Atom_SindB.offset((n + 1 as ::core::ffi::c_int) as isize))
                                    .offset(m as isize);
                                while i
                                    <= *(*Atom_EindB.offset((n + 1 as ::core::ffi::c_int) as isize))
                                        .offset(m as isize)
                                {
                                    'port_c_scope_14980: {
                                        GA = *(*Atom_Index_BC
                                            .offset((n + 1 as ::core::ffi::c_int) as isize))
                                        .offset(i as isize);
                                        i0 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_14983: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j <= *CGlobals::FNAN.offset(GA as isize) {
                                                'port_c_scope_15133: {
                                                    po = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_15135: {
                                                        p = *(*Atom_SindB.offset(
                                                            (n + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(m as isize);
                                                        while p
                                                            <= *(*Atom_EindB.offset(
                                                                (n + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(m as isize)
                                                        {
                                                            if *(*CGlobals::natn
                                                                .offset(GA as isize))
                                                            .offset(j as isize)
                                                                == *(*Atom_Index_BC.offset(
                                                                    (n + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize)
                                                            {
                                                                k1 = p - *(*Atom_SindB.offset(
                                                                    (n + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(m as isize)
                                                                    + 1 as ::core::ffi::c_int;
                                                                po = 1 as ::core::ffi::c_int;
                                                                break;
                                                            } else {
                                                                p += 1;
                                                            }
                                                        }
                                                    }
                                                    if po == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_15138: {
                                                            *(*NN_natn.offset(
                                                                (i - *(*Atom_SindB.offset(
                                                                    (n + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(m as isize)
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i0 as isize) = k1;
                                                            *(*NN_ncn.offset(
                                                                (i - *(*Atom_SindB.offset(
                                                                    (n + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(m as isize)
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(i0 as isize) =
                                                                *(*CGlobals::ncn
                                                                    .offset(GA as isize))
                                                                .offset(j as isize);
                                                            i0 += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                        *NN_FNAN.offset(
                                            (i - *(*Atom_SindB
                                                .offset((n + 1 as ::core::ffi::c_int) as isize))
                                            .offset(m as isize)
                                                + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) = i0 - 1 as ::core::ffi::c_int;
                                        'port_c_scope_14985: {
                                            k = 1 as ::core::ffi::c_int;
                                            while k <= 3 as ::core::ffi::c_int {
                                                'port_c_scope_14989: {
                                                    *(*Cell_Gxyz2.offset(k as isize)).offset(
                                                        (i - *(*Atom_SindB.offset(
                                                            (n + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(m as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = *(*CGlobals::Cell_Gxyz.offset(GA as isize))
                                                        .offset(k as isize);
                                                    *(*OG2G.offset(k as isize)).offset(
                                                        (i - *(*Atom_SindB.offset(
                                                            (n + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(m as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = GA;
                                                    *(*G2OG.offset(k as isize)).offset(
                                                        (i - *(*Atom_SindB.offset(
                                                            (n + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(m as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = i - *(*Atom_SindB.offset(
                                                        (n + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(m as isize)
                                                        + 1 as ::core::ffi::c_int;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            Latomnum = *(*Atom_EindB
                                .offset((n + 1 as ::core::ffi::c_int) as isize))
                            .offset(m as isize)
                                - *(*Atom_SindB.offset((n + 1 as ::core::ffi::c_int) as isize))
                                    .offset(m as isize)
                                + 1 as ::core::ffi::c_int;
                            if (0 as ::core::ffi::c_int) < Latomnum {
                                'port_c_scope_13013: {
                                    Bisection_System(
                                        Latomnum,
                                        Cell_Gxyz2,
                                        OG2G,
                                        G2OG,
                                        NN_FNAN,
                                        NN_natn,
                                        NN_ncn,
                                        OGmin,
                                        OGmax,
                                        &raw mut num0,
                                        &raw mut numb,
                                        &raw mut num1,
                                    );
                                }
                            } else {
                                'port_c_scope_13014: {
                                    num0 = 0 as ::core::ffi::c_int;
                                    numb = 0 as ::core::ffi::c_int;
                                    num1 = 0 as ::core::ffi::c_int;
                                }
                            }
                            *(*Atom_EindC.offset(n as isize)).offset(m as isize) = *(*Atom_EindB
                                .offset((n + 1 as ::core::ffi::c_int) as isize))
                            .offset(m as isize);
                            *(*Atom_SindC.offset(n as isize)).offset(m as isize) =
                                *(*Atom_EindC.offset(n as isize)).offset(m as isize)
                                    + 1 as ::core::ffi::c_int
                                    - numb;
                            'port_c_scope_12628: {
                                i = *(*Atom_SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*Atom_EindC.offset(n as isize)).offset(m as isize) {
                                    'port_c_scope_12903: {
                                        *(*Atom_Index_BC.offset(n as isize)).offset(i as isize) =
                                            *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (num0 + i
                                                        - *(*Atom_SindC.offset(n as isize))
                                                            .offset(m as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                );
                                    }
                                    i += 1;
                                }
                            }
                            *(*Atom_SindB.offset(n as isize))
                                .offset((2 as ::core::ffi::c_int * m) as isize) = *(*Atom_SindB
                                .offset((n + 1 as ::core::ffi::c_int) as isize))
                            .offset(m as isize);
                            *(*Atom_EindB.offset(n as isize))
                                .offset((2 as ::core::ffi::c_int * m) as isize) = *(*Atom_SindB
                                .offset(n as isize))
                            .offset((2 as ::core::ffi::c_int * m) as isize)
                                + num0
                                - 1 as ::core::ffi::c_int;
                            *(*Atom_SindB.offset(n as isize)).offset(
                                (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int) as isize,
                            ) = *(*Atom_EindB.offset(n as isize))
                                .offset((2 as ::core::ffi::c_int * m) as isize)
                                + 1 as ::core::ffi::c_int;
                            *(*Atom_EindB.offset(n as isize)).offset(
                                (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int) as isize,
                            ) = *(*Atom_SindB.offset(n as isize)).offset(
                                (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int) as isize,
                            ) + num1
                                - 1 as ::core::ffi::c_int;
                            'port_c_scope_12633: {
                                i = *(*Atom_SindB.offset(n as isize))
                                    .offset((2 as ::core::ffi::c_int * m) as isize);
                                while i
                                    <= *(*Atom_EindB.offset(n as isize))
                                        .offset((2 as ::core::ffi::c_int * m) as isize)
                                {
                                    'port_c_scope_12720: {
                                        *(*Atom_Index_BC.offset(n as isize)).offset(i as isize) =
                                            *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (i - *(*Atom_SindB.offset(n as isize)).offset(
                                                        (2 as ::core::ffi::c_int * m) as isize,
                                                    ) + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                );
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_12634: {
                                i = *(*Atom_SindB.offset(n as isize)).offset(
                                    (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int)
                                        as isize,
                                );
                                while i
                                    <= *(*Atom_EindB.offset(n as isize)).offset(
                                        (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int)
                                            as isize,
                                    )
                                {
                                    'port_c_scope_12638: {
                                        *(*Atom_Index_BC.offset(n as isize)).offset(i as isize) =
                                            *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (num0 + numb + i
                                                        - *(*Atom_SindB.offset(n as isize)).offset(
                                                            (2 as ::core::ffi::c_int * m
                                                                + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        )
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                );
                                    }
                                    i += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                mp *= 2 as ::core::ffi::c_int;
            }
            n -= 1;
        }
    }
    mp = mpmax;
    'port_c_scope_11524: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_12458: {
                'port_c_scope_12459: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_12536: {
                            'port_c_scope_12537: {
                                i = *(*Atom_SindB.offset(n as isize)).offset(m as isize);
                                while i <= *(*Atom_EindB.offset(n as isize)).offset(m as isize) {
                                    'port_c_scope_12541: {
                                        *(*Atom_Index_BC
                                            .offset((n + 1 as ::core::ffi::c_int) as isize))
                                        .offset(i as isize) =
                                            *(*Atom_Index_BC.offset(n as isize)).offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                'port_c_scope_12460: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp / 2 as ::core::ffi::c_int {
                        'port_c_scope_12468: {
                            'port_c_scope_12469: {
                                i = *(*Atom_SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*Atom_EindC.offset(n as isize)).offset(m as isize) {
                                    'port_c_scope_12473: {
                                        *(*Atom_Index_BC
                                            .offset((n + 1 as ::core::ffi::c_int) as isize))
                                        .offset(i as isize) =
                                            *(*Atom_Index_BC.offset(n as isize)).offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    *Depth_Level = nl;
    *Number_Division = mpmax;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_11528: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_12390: {
                Gc_AN = *(*Atom_Index_BC.offset(nl as isize)).offset(i as isize);
                *MP2.offset(i as isize) = Anum;
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    mp = mpmax;
    'port_c_scope_11530: {
        n = 0 as ::core::ffi::c_int;
        while n < nl + 1 as ::core::ffi::c_int {
            'port_c_scope_12148: {
                'port_c_scope_12149: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_12157: {
                            i = *(*Atom_SindB.offset(n as isize)).offset(m as isize);
                            *(*CGlobals::SindB.offset(n as isize)).offset(m as isize) =
                                *MP2.offset(i as isize) - 1 as ::core::ffi::c_int;
                            i = *(*Atom_EindB.offset(n as isize)).offset(m as isize);
                            Gc_AN = *(*Atom_Index_BC.offset(n as isize)).offset(i as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            *(*CGlobals::EindB.offset(n as isize)).offset(m as isize) = *MP2
                                .offset(i as isize)
                                + *CGlobals::Spe_Total_CNO.offset(wanA as isize)
                                - 2 as ::core::ffi::c_int;
                            'port_c_scope_12164: {
                                i = *(*Atom_SindB.offset(n as isize)).offset(m as isize);
                                while i <= *(*Atom_EindB.offset(n as isize)).offset(m as isize) {
                                    'port_c_scope_12168: {
                                        Gc_AN =
                                            *(*Atom_Index_BC.offset(n as isize)).offset(i as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(i as isize);
                                        'port_c_scope_12172: {
                                            j = *MP.offset(Gc_AN as isize);
                                            while j < *MP.offset(Gc_AN as isize)
                                                + *CGlobals::Spe_Total_CNO.offset(wanA as isize)
                                            {
                                                'port_c_scope_12176: {
                                                    *(*CGlobals::Index_BC.offset(n as isize))
                                                        .offset(
                                                            (i0 - 1 as ::core::ffi::c_int) as isize,
                                                        ) = j - 1 as ::core::ffi::c_int;
                                                    i0 += 1;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_11532: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_11898: {
                'port_c_scope_11899: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_11908: {
                            i = *(*Atom_SindC.offset(n as isize)).offset(m as isize);
                            *(*CGlobals::SindC.offset(n as isize)).offset(m as isize) =
                                *MP2.offset(i as isize) - 1 as ::core::ffi::c_int;
                            i = *(*Atom_EindC.offset(n as isize)).offset(m as isize);
                            Gc_AN = *(*Atom_Index_BC.offset(n as isize)).offset(i as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            *(*CGlobals::EindC.offset(n as isize)).offset(m as isize) = *MP2
                                .offset(i as isize)
                                + *CGlobals::Spe_Total_CNO.offset(wanA as isize)
                                - 2 as ::core::ffi::c_int;
                            'port_c_scope_11915: {
                                i = *(*Atom_SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*Atom_EindC.offset(n as isize)).offset(m as isize) {
                                    'port_c_scope_11919: {
                                        Gc_AN =
                                            *(*Atom_Index_BC.offset(n as isize)).offset(i as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        i0 = *MP2.offset(i as isize);
                                        'port_c_scope_11923: {
                                            j = *MP.offset(Gc_AN as isize);
                                            while j < *MP.offset(Gc_AN as isize)
                                                + *CGlobals::Spe_Total_CNO.offset(wanA as isize)
                                            {
                                                'port_c_scope_11927: {
                                                    *(*CGlobals::Index_BC.offset(n as isize))
                                                        .offset(
                                                            (i0 - 1 as ::core::ffi::c_int) as isize,
                                                        ) = j - 1 as ::core::ffi::c_int;
                                                    i0 += 1;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    free(MP2 as *mut ::core::ffi::c_void);
    free(NN_FNAN as *mut ::core::ffi::c_void);
    'port_c_scope_11535: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_11861: {
                free(*NN_natn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(NN_natn as *mut ::core::ffi::c_void);
    'port_c_scope_11537: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_11830: {
                free(*NN_ncn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(NN_ncn as *mut ::core::ffi::c_void);
    free(OGmax as *mut ::core::ffi::c_void);
    free(OGmin as *mut ::core::ffi::c_void);
    'port_c_scope_11541: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_11787: {
                free(*G2OG.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(G2OG as *mut ::core::ffi::c_void);
    'port_c_scope_11543: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_11758: {
                free(*OG2G.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(OG2G as *mut ::core::ffi::c_void);
    'port_c_scope_11545: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_11728: {
                free(*Cell_Gxyz2.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(Cell_Gxyz2 as *mut ::core::ffi::c_void);
    'port_c_scope_11547: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_11698: {
                free(*Atom_EindC.offset(n as isize) as *mut ::core::ffi::c_void);
            }
            n += 1;
        }
    }
    free(Atom_EindC as *mut ::core::ffi::c_void);
    'port_c_scope_11549: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_11668: {
                free(*Atom_SindC.offset(n as isize) as *mut ::core::ffi::c_void);
            }
            n += 1;
        }
    }
    free(Atom_SindC as *mut ::core::ffi::c_void);
    'port_c_scope_11551: {
        n = 0 as ::core::ffi::c_int;
        while n < nl + 1 as ::core::ffi::c_int {
            'port_c_scope_11635: {
                free(*Atom_EindB.offset(n as isize) as *mut ::core::ffi::c_void);
            }
            n += 1;
        }
    }
    free(Atom_EindB as *mut ::core::ffi::c_void);
    'port_c_scope_11553: {
        n = 0 as ::core::ffi::c_int;
        while n < nl + 1 as ::core::ffi::c_int {
            'port_c_scope_11602: {
                free(*Atom_SindB.offset(n as isize) as *mut ::core::ffi::c_void);
            }
            n += 1;
        }
    }
    free(Atom_SindB as *mut ::core::ffi::c_void);
    'port_c_scope_11555: {
        n = 0 as ::core::ffi::c_int;
        while n < nl + 1 as ::core::ffi::c_int {
            'port_c_scope_11567: {
                free(*Atom_Index_BC.offset(n as isize) as *mut ::core::ffi::c_void);
            }
            n += 1;
        }
    }
    free(Atom_Index_BC as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Bisection_System(
    mut Latomnum: ::core::ffi::c_int,
    mut Cell_Gxyz2: *mut *mut ::core::ffi::c_double,
    mut OG2G: *mut *mut ::core::ffi::c_int,
    mut G2OG: *mut *mut ::core::ffi::c_int,
    mut NN_FNAN: *mut ::core::ffi::c_int,
    mut NN_natn: *mut *mut ::core::ffi::c_int,
    mut NN_ncn: *mut *mut ::core::ffi::c_int,
    mut OGmin: *mut ::core::ffi::c_int,
    mut OGmax: *mut ::core::ffi::c_int,
    mut num0: *mut ::core::ffi::c_int,
    mut numb: *mut ::core::ffi::c_int,
    mut num1: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut AN0: ::core::ffi::c_int = 0;
    let mut AN1: ::core::ffi::c_int = 0;
    let mut AN2: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut nmin: ::core::ffi::c_int = 0;
    let mut nmax: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut OGh_AN: ::core::ffi::c_int = 0;
    let mut FNAN_min: ::core::ffi::c_int = 0;
    let mut OG_max: ::core::ffi::c_int = 0;
    let mut OG_min: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut OG_min0: ::core::ffi::c_int = 0;
    let mut OG_max0: ::core::ffi::c_int = 0;
    let mut diff_n: ::core::ffi::c_int = 0;
    let mut nmin0: ::core::ffi::c_int = 0;
    let mut nmax0: ::core::ffi::c_int = 0;
    let mut abc_n0: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_nb: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_n1: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_OG_max: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_OG_min: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_nmax: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_nmin: [::core::ffi::c_int; 4] = [0; 4];
    let mut abc_mag: [::core::ffi::c_int; 4] = [0; 4];
    let mut n0: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut nb: ::core::ffi::c_int = 0;
    let mut n00: ::core::ffi::c_int = 0;
    let mut nb0: ::core::ffi::c_int = 0;
    let mut n10: ::core::ffi::c_int = 0;
    let mut k0: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut longtail_flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut rcut: ::core::ffi::c_double = 0.;
    let mut max_rcut: ::core::ffi::c_double = 0.;
    let mut min_rcut: ::core::ffi::c_double = 0.;
    longtail_flag = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((Latomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_13084: {
        i = 0 as ::core::ffi::c_int;
        while i < Latomnum + 1 as ::core::ffi::c_int {
            *longtail_flag.offset(i as isize) = 0 as ::core::ffi::c_int;
            i += 1;
        }
    }
    max_rcut = -100000.0f64;
    min_rcut = 100000.0f64;
    'port_c_scope_13087: {
        AN0 = 1 as ::core::ffi::c_int;
        while AN0 <= Latomnum {
            'port_c_scope_14837: {
                AN1 = *(*OG2G.offset(1 as ::core::ffi::c_int as isize)).offset(AN0 as isize);
                wanA = *CGlobals::WhatSpecies.offset(AN1 as isize);
                rcut = *CGlobals::Spe_Atom_Cut1.offset(wanA as isize);
                if max_rcut < rcut {
                    max_rcut = rcut;
                }
                if rcut < min_rcut {
                    min_rcut = rcut;
                }
            }
            AN0 += 1;
        }
    }
    if 1.5f64 <= max_rcut / min_rcut {
        'port_c_scope_14761: {
            'port_c_scope_14762: {
                AN0 = 1 as ::core::ffi::c_int;
                while AN0 <= Latomnum {
                    'port_c_scope_14766: {
                        AN1 =
                            *(*OG2G.offset(1 as ::core::ffi::c_int as isize)).offset(AN0 as isize);
                        wanA = *CGlobals::WhatSpecies.offset(AN1 as isize);
                        rcut = *CGlobals::Spe_Atom_Cut1.offset(wanA as isize);
                        if 1.5f64 <= rcut / min_rcut {
                            'port_c_scope_14772: {
                                *longtail_flag.offset(AN0 as isize) = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    AN0 += 1;
                }
            }
        }
    }
    'port_c_scope_13089: {
        k = 1 as ::core::ffi::c_int;
        while k <= 3 as ::core::ffi::c_int {
            'port_c_scope_13816: {
                qsort_double3(
                    Latomnum as ::core::ffi::c_long,
                    *Cell_Gxyz2.offset(k as isize),
                    *OG2G.offset(k as isize),
                    *G2OG.offset(k as isize),
                );
                'port_c_scope_13818: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= Latomnum {
                        'port_c_scope_14686: {
                            AN0 = *(*G2OG.offset(k as isize)).offset(i as isize);
                            *(*G2OG.offset(0 as ::core::ffi::c_int as isize))
                                .offset(AN0 as isize) = i;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_13819: {
                    AN0 = 1 as ::core::ffi::c_int;
                    while AN0 <= Latomnum {
                        'port_c_scope_14497: {
                            AN1 = *(*G2OG.offset(k as isize)).offset(AN0 as isize);
                            if *longtail_flag.offset(AN1 as isize) == 0 as ::core::ffi::c_int {
                                'port_c_scope_14519: {
                                    nmin = 1000000 as ::core::ffi::c_int;
                                    nmax = -(1000000 as ::core::ffi::c_int);
                                    'port_c_scope_14537: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *NN_FNAN.offset(AN1 as isize) {
                                            'port_c_scope_14541: {
                                                AN2 = *(*NN_natn.offset(AN1 as isize))
                                                    .offset(h_AN as isize);
                                                Rn = *(*NN_ncn.offset(AN1 as isize))
                                                    .offset(h_AN as isize);
                                                l = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                    .offset(k as isize);
                                                n = *(*G2OG
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(AN2 as isize)
                                                    - 1 as ::core::ffi::c_int
                                                    + Latomnum * l;
                                                if *longtail_flag.offset(AN2 as isize)
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_14548: {
                                                        if nmax < n {
                                                            nmax = n;
                                                        }
                                                        if n < nmin {
                                                            nmin = n;
                                                        }
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_14520: {
                                    nmin = AN0 - 1 as ::core::ffi::c_int;
                                    nmax = AN0 - 1 as ::core::ffi::c_int;
                                }
                            }
                            *OGmin.offset(AN0 as isize) = nmin;
                            *OGmax.offset(AN0 as isize) = nmax;
                        }
                        AN0 += 1;
                    }
                }
                FNAN_min = 1000000 as ::core::ffi::c_int;
                'port_c_scope_13821: {
                    AN0 = 1 as ::core::ffi::c_int;
                    while AN0 <= Latomnum {
                        'port_c_scope_14433: {
                            AN1 = *(*G2OG.offset(k as isize)).offset(AN0 as isize);
                            if *longtail_flag.offset(AN1 as isize) == 0 as ::core::ffi::c_int {
                                'port_c_scope_14437: {
                                    if *NN_FNAN.offset(AN1 as isize) < FNAN_min {
                                        'port_c_scope_14440: {
                                            FNAN_min = *NN_FNAN.offset(AN1 as isize);
                                            OG_min = AN0;
                                        }
                                    }
                                }
                            }
                        }
                        AN0 += 1;
                    }
                }
                po = 0 as ::core::ffi::c_int;
                OG_max = OG_min;
                nmin = *OGmin.offset(OG_min as isize);
                nmax = *OGmax.offset(OG_min as isize);
                diff_n = 1000000 as ::core::ffi::c_int;
                OG_min0 = OG_min;
                OG_max0 = OG_max;
                nmin0 = nmin;
                nmax0 = nmax;
                loop {
                    'port_c_scope_13904: {
                        if *OGmin.offset(OG_max as isize) < nmin {
                            nmin = *OGmin.offset(OG_max as isize);
                        }
                        if nmax < *OGmax.offset(OG_max as isize) {
                            nmax = *OGmax.offset(OG_max as isize);
                        }
                        if *OGmin.offset(OG_min as isize) < nmin {
                            nmin = *OGmin.offset(OG_min as isize);
                        }
                        if nmax < *OGmax.offset(OG_min as isize) {
                            nmax = *OGmax.offset(OG_min as isize);
                        }
                        n0 = OG_max - OG_min + 1 as ::core::ffi::c_int;
                        nb = nmax - nmin + 1 as ::core::ffi::c_int - n0;
                        n1 = Latomnum - (n0 + nb);
                        'port_c_scope_13917: {
                            AN0 = 0 as ::core::ffi::c_int;
                            while AN0 <= Latomnum {
                                *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(AN0 as isize) = 0 as ::core::ffi::c_int;
                                AN0 += 1;
                            }
                        }
                        'port_c_scope_13918: {
                            AN0 = OG_min;
                            while AN0 <= OG_max {
                                'port_c_scope_14227: {
                                    AN1 = *(*G2OG.offset(k as isize)).offset(AN0 as isize);
                                    *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(AN1 as isize) = 10 as ::core::ffi::c_int;
                                }
                                AN0 += 1;
                            }
                        }
                        'port_c_scope_13919: {
                            AN0 = nmin;
                            while AN0 <= nmax {
                                'port_c_scope_14137: {
                                    if 0 as ::core::ffi::c_int <= AN0 {
                                        'port_c_scope_14177: {
                                            AN1 = AN0 % Latomnum + 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_14178: {
                                            AN1 = AN0;
                                            loop {
                                                'port_c_scope_14188: {
                                                    AN1 += Latomnum;
                                                }
                                                if !(AN1 < 0 as ::core::ffi::c_int) {
                                                    break;
                                                }
                                            }
                                            AN1 = AN1 + 1 as ::core::ffi::c_int;
                                        }
                                    }
                                    AN2 = *(*G2OG.offset(k as isize)).offset(AN1 as isize);
                                    if *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(AN2 as isize)
                                        == 0 as ::core::ffi::c_int
                                    {
                                        *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(AN2 as isize) = 20 as ::core::ffi::c_int;
                                    }
                                }
                                AN0 += 1;
                            }
                        }
                        'port_c_scope_13920: {
                            AN0 = 1 as ::core::ffi::c_int;
                            while AN0 <= Latomnum {
                                'port_c_scope_14102: {
                                    if *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(AN0 as isize)
                                        == 0 as ::core::ffi::c_int
                                    {
                                        *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(AN0 as isize) = 30 as ::core::ffi::c_int;
                                    }
                                }
                                AN0 += 1;
                            }
                        }
                        'port_c_scope_13921: {
                            AN0 = 1 as ::core::ffi::c_int;
                            while AN0 <= Latomnum {
                                'port_c_scope_14034: {
                                    if *longtail_flag.offset(AN0 as isize)
                                        == 1 as ::core::ffi::c_int
                                        && *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(AN0 as isize)
                                            == 10 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_14065: {
                                            n0 -= 1;
                                            nb += 1;
                                        }
                                    }
                                    if *longtail_flag.offset(AN0 as isize)
                                        == 1 as ::core::ffi::c_int
                                        && *(*OG2G.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(AN0 as isize)
                                            == 30 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_14038: {
                                            n1 -= 1;
                                            nb += 1;
                                        }
                                    }
                                }
                                AN0 += 1;
                            }
                        }
                        if abs(n1 - n0) <= diff_n {
                            'port_c_scope_13968: {
                                diff_n = abs(n1 - n0);
                                OG_min0 = OG_min;
                                OG_max0 = OG_max;
                                nmin0 = nmin;
                                nmax0 = nmax;
                                n00 = n0;
                                nb0 = nb;
                                n10 = n1;
                            }
                        } else {
                            'port_c_scope_13969: {
                                po = 1 as ::core::ffi::c_int;
                            }
                        }
                        if Latomnum <= nmax - nmin + 1 as ::core::ffi::c_int {
                            'port_c_scope_13950: {
                                po = 2 as ::core::ffi::c_int;
                            }
                        }
                        if po == 0 as ::core::ffi::c_int {
                            'port_c_scope_13926: {
                                if OG_max < Latomnum {
                                    OG_max += 1;
                                } else if (1 as ::core::ffi::c_int) < OG_min {
                                    OG_min -= 1;
                                }
                            }
                        }
                    }
                    if !(po == 0 as ::core::ffi::c_int) {
                        break;
                    }
                }
                abc_OG_max[k as usize] = OG_max0;
                abc_OG_min[k as usize] = OG_min0;
                abc_nmax[k as usize] = nmax0;
                abc_nmin[k as usize] = nmin0;
                abc_n0[k as usize] = n00;
                abc_nb[k as usize] = nb0;
                abc_n1[k as usize] = n10;
            }
            k += 1;
        }
    }
    abc_mag[1 as ::core::ffi::c_int as usize] =
        abs(abc_n0[1 as ::core::ffi::c_int as usize] - abc_n1[1 as ::core::ffi::c_int as usize])
            + abc_nb[1 as ::core::ffi::c_int as usize];
    abc_mag[2 as ::core::ffi::c_int as usize] =
        abs(abc_n0[2 as ::core::ffi::c_int as usize] - abc_n1[2 as ::core::ffi::c_int as usize])
            + abc_nb[2 as ::core::ffi::c_int as usize];
    abc_mag[3 as ::core::ffi::c_int as usize] =
        abs(abc_n0[3 as ::core::ffi::c_int as usize] - abc_n1[3 as ::core::ffi::c_int as usize])
            + abc_nb[3 as ::core::ffi::c_int as usize];
    if abc_mag[1 as ::core::ffi::c_int as usize] <= abc_mag[2 as ::core::ffi::c_int as usize] {
        k0 = 1 as ::core::ffi::c_int;
    } else {
        k0 = 2 as ::core::ffi::c_int;
    }
    if abc_mag[3 as ::core::ffi::c_int as usize] < abc_mag[k0 as usize] {
        k0 = 3 as ::core::ffi::c_int;
    }
    n = 1 as ::core::ffi::c_int;
    'port_c_scope_13096: {
        AN0 = abc_OG_min[k0 as usize];
        while AN0 < abc_OG_min[k0 as usize] + abc_n0[k0 as usize] {
            'port_c_scope_13613: {
                AN1 = *(*G2OG.offset(k0 as isize)).offset(AN0 as isize);
                if *longtail_flag.offset(AN1 as isize) != 1 as ::core::ffi::c_int {
                    'port_c_scope_13617: {
                        *(*G2OG.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize) =
                            *(*OG2G.offset(k0 as isize)).offset(AN0 as isize);
                        *(*OG2G.offset(k0 as isize)).offset(AN0 as isize) =
                            -(1 as ::core::ffi::c_int);
                        n += 1;
                    }
                }
            }
            AN0 += 1;
        }
    }
    'port_c_scope_13097: {
        AN0 = abc_OG_min[k0 as usize];
        while AN0 < abc_OG_min[k0 as usize] + abc_n0[k0 as usize] {
            'port_c_scope_13524: {
                AN1 = *(*G2OG.offset(k0 as isize)).offset(AN0 as isize);
                if *longtail_flag.offset(AN1 as isize) == 1 as ::core::ffi::c_int {
                    'port_c_scope_13528: {
                        *(*G2OG.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize) =
                            *(*OG2G.offset(k0 as isize)).offset(AN0 as isize);
                        *(*OG2G.offset(k0 as isize)).offset(AN0 as isize) =
                            -(1 as ::core::ffi::c_int);
                        n += 1;
                    }
                }
            }
            AN0 += 1;
        }
    }
    'port_c_scope_13098: {
        AN0 = abc_nmin[k0 as usize];
        while AN0 <= abc_nmax[k0 as usize] {
            'port_c_scope_13410: {
                if 0 as ::core::ffi::c_int <= AN0 {
                    'port_c_scope_13464: {
                        AN1 = AN0 % Latomnum + 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_13465: {
                        AN1 = AN0;
                        loop {
                            'port_c_scope_13475: {
                                AN1 += Latomnum;
                            }
                            if !(AN1 < 0 as ::core::ffi::c_int) {
                                break;
                            }
                        }
                        AN1 = AN1 + 1 as ::core::ffi::c_int;
                    }
                }
                if *(*OG2G.offset(k0 as isize)).offset(AN1 as isize) != -(1 as ::core::ffi::c_int) {
                    'port_c_scope_13414: {
                        *(*G2OG.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize) =
                            *(*OG2G.offset(k0 as isize)).offset(AN1 as isize);
                        *(*OG2G.offset(k0 as isize)).offset(AN1 as isize) =
                            -(1 as ::core::ffi::c_int);
                        n += 1;
                    }
                }
            }
            AN0 += 1;
        }
    }
    'port_c_scope_13099: {
        AN0 = 1 as ::core::ffi::c_int;
        while AN0 <= Latomnum {
            'port_c_scope_13325: {
                AN1 = *(*G2OG.offset(k0 as isize)).offset(AN0 as isize);
                if *(*OG2G.offset(k0 as isize)).offset(AN0 as isize) != -(1 as ::core::ffi::c_int)
                    && *longtail_flag.offset(AN1 as isize) == 1 as ::core::ffi::c_int
                {
                    'port_c_scope_13329: {
                        *(*G2OG.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize) =
                            *(*OG2G.offset(k0 as isize)).offset(AN0 as isize);
                        *(*OG2G.offset(k0 as isize)).offset(AN0 as isize) =
                            -(1 as ::core::ffi::c_int);
                        n += 1;
                    }
                }
            }
            AN0 += 1;
        }
    }
    'port_c_scope_13100: {
        AN0 = 1 as ::core::ffi::c_int;
        while AN0 <= Latomnum {
            'port_c_scope_13238: {
                AN1 = *(*G2OG.offset(k0 as isize)).offset(AN0 as isize);
                if *(*OG2G.offset(k0 as isize)).offset(AN0 as isize) != -(1 as ::core::ffi::c_int)
                    && *longtail_flag.offset(AN1 as isize) != 1 as ::core::ffi::c_int
                {
                    'port_c_scope_13242: {
                        *(*G2OG.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize) =
                            *(*OG2G.offset(k0 as isize)).offset(AN0 as isize);
                        *(*OG2G.offset(k0 as isize)).offset(AN0 as isize) =
                            -(1 as ::core::ffi::c_int);
                        n += 1;
                    }
                }
            }
            AN0 += 1;
        }
    }
    if n - 1 as ::core::ffi::c_int != Latomnum {
        'port_c_scope_13211: {
            printf(b"Could not bisect\n\0" as *const u8 as *const ::core::ffi::c_char);
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    }
    n0 = abc_n0[k0 as usize];
    nb = abc_nb[k0 as usize];
    n1 = abc_n1[k0 as usize];
    'port_c_scope_13105: {
        n = 1 as ::core::ffi::c_int;
        while n <= Latomnum {
            'port_c_scope_13154: {
                *(*OG2G.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize) =
                    *(*G2OG.offset(0 as ::core::ffi::c_int as isize)).offset(n as isize);
            }
            n += 1;
        }
    }
    *num0 = abc_n0[k0 as usize];
    *numb = abc_nb[k0 as usize];
    *num1 = abc_n1[k0 as usize];
    free(longtail_flag as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn OND_Solver(
    mut mode: *mut ::core::ffi::c_char,
    mut myid: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut myid2: ::core::ffi::c_int,
    mut numprocs2: ::core::ffi::c_int,
    mut Nloop1: ::core::ffi::c_int,
    mut MPI_Comm: MPI_Comm,
    mut spin: ::core::ffi::c_int,
    mut Epoint: ::core::ffi::c_int,
    mut Real_Ene: ::core::ffi::c_double,
    mut Nmat: ::core::ffi::c_int,
    mut NZE: *mut ::core::ffi::c_int,
    mut PZE: *mut ::core::ffi::c_int,
    mut nl: ::core::ffi::c_int,
    mut mpmax: ::core::ffi::c_int,
    mut Trial_ChemP: ::core::ffi::c_double,
    mut Hall: *mut *mut ::core::ffi::c_double,
    mut Sall: *mut ::core::ffi::c_double,
    mut DMall: *mut *mut ::core::ffi::c_double,
    mut WRG: *mut *mut ::core::ffi::c_double,
    mut conv_index_row: *mut ::core::ffi::c_int,
    mut conv_index_col: *mut ::core::ffi::c_int,
    mut conv_ind2: *mut *mut ::core::ffi::c_int,
    mut TNZE: ::core::ffi::c_int,
) {
    let mut po: ::core::ffi::c_int = 0;
    let mut TNZE2: ::core::ffi::c_int = 0;
    let mut TNZE3: ::core::ffi::c_int = 0;
    let mut col: ::core::ffi::c_int = 0;
    let mut row: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut Tx: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Ti: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Tp: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Tp0: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tol: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut stime1: ::core::ffi::c_double = 0.;
    let mut etime1: ::core::ffi::c_double = 0.;
    let mut stime2: ::core::ffi::c_double = 0.;
    let mut etime2: ::core::ffi::c_double = 0.;
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut weight: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut io: ::core::ffi::c_int = 0;
    let mut jo: ::core::ffi::c_int = 0;
    let mut jo_min: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m0: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut m3: ::core::ffi::c_int = 0;
    let mut m4: ::core::ffi::c_int = 0;
    let mut m5: ::core::ffi::c_int = 0;
    let mut n0: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut mp0: ::core::ffi::c_int = 0;
    let mut nsr: ::core::ffi::c_int = 0;
    let mut nb0: ::core::ffi::c_int = 0;
    let mut nb1: ::core::ffi::c_int = 0;
    let mut nc: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut mp: ::core::ffi::c_int = 0;
    let mut mm: ::core::ffi::c_int = 0;
    let mut numa: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut j3: ::core::ffi::c_int = 0;
    let mut nsa: ::core::ffi::c_int = 0;
    let mut nsc: ::core::ffi::c_int = 0;
    let mut nsc2: ::core::ffi::c_int = 0;
    let mut nsb: ::core::ffi::c_int = 0;
    let mut max_nsc: ::core::ffi::c_int = 0;
    let mut max_nsb: ::core::ffi::c_int = 0;
    let mut max_nsa: ::core::ffi::c_int = 0;
    let mut dcsum0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dcsum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dcsum2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dcsum3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dcsum4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut time1a: ::core::ffi::c_double = 0.;
    let mut time1a2: ::core::ffi::c_double = 0.;
    let mut time1a1: ::core::ffi::c_double = 0.;
    let mut time1a0: ::core::ffi::c_double = 0.;
    let mut time1b: ::core::ffi::c_double = 0.;
    let mut time1c: ::core::ffi::c_double = 0.;
    let mut time1d: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time41: ::core::ffi::c_double = 0.;
    let mut time42: ::core::ffi::c_double = 0.;
    let mut time31: ::core::ffi::c_double = 0.;
    let mut time32: ::core::ffi::c_double = 0.;
    let mut time33: ::core::ffi::c_double = 0.;
    let mut time34: ::core::ffi::c_double = 0.;
    let mut time51: ::core::ffi::c_double = 0.;
    let mut time52: ::core::ffi::c_double = 0.;
    let mut time53: ::core::ffi::c_double = 0.;
    let mut time54: ::core::ffi::c_double = 0.;
    let mut time55: ::core::ffi::c_double = 0.;
    let mut numop1: ::core::ffi::c_double = 0.;
    let mut numop2: ::core::ffi::c_double = 0.;
    let mut numop0: ::core::ffi::c_double = 0.;
    let mut al: dcomplex = dcomplex { r: 0., i: 0. };
    let mut be: dcomplex = dcomplex { r: 0., i: 0. };
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Row2ID: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut size0: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut k0: ::core::ffi::c_int = 0;
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Request;
    al.r = 1.0f64;
    al.i = 0.0f64;
    be.r = 0.0f64;
    be.i = 0.0f64;
    numop1 = 0.0f64;
    numop2 = 0.0f64;
    time1 = 0.0f64;
    time1a = 0.0f64;
    time1a0 = 0.0f64;
    time1a1 = 0.0f64;
    time1a2 = 0.0f64;
    time1b = 0.0f64;
    time1c = 0.0f64;
    time1d = 0.0f64;
    time2 = 0.0f64;
    time3 = 0.0f64;
    time31 = 0.0f64;
    time32 = 0.0f64;
    time33 = 0.0f64;
    time34 = 0.0f64;
    time4 = 0.0f64;
    time41 = 0.0f64;
    time42 = 0.0f64;
    time5 = 0.0f64;
    time51 = 0.0f64;
    time52 = 0.0f64;
    time53 = 0.0f64;
    time54 = 0.0f64;
    time55 = 0.0f64;
    time6 = 0.0f64;
    dtime(&raw mut stime);
    dtime(&raw mut stime1);
    if strcasecmp(
        mode,
        b"contour\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_32344: {
            if *CGlobals::ON2_method.offset(Epoint as isize) == 1 as ::core::ffi::c_int {
                'port_c_scope_32526: {
                    alpha = Port_rcadd(
                        Trial_ChemP,
                        Port_crmul(
                            Port_c(0.0f64, 1.0f64),
                            (*CGlobals::ON2_zp.offset(Epoint as isize)).i / CGlobals::Beta,
                        ),
                    );
                    weight = Port_c(
                        -2.0f64 * (*CGlobals::ON2_Rp.offset(Epoint as isize)).r / CGlobals::Beta,
                        0.0f64,
                    );
                }
            } else if *CGlobals::ON2_method.offset(Epoint as isize) == 2 as ::core::ffi::c_int {
                'port_c_scope_32529: {
                    alpha = Port_rcadd(
                        (*CGlobals::ON2_zp.offset(Epoint as isize)).r,
                        Port_crmul(
                            Port_c(0.0f64, 1.0f64),
                            (*CGlobals::ON2_zp.offset(Epoint as isize)).i,
                        ),
                    );
                    weight = Port_crmul(
                        Port_c(0.0f64, 1.0f64),
                        (*CGlobals::ON2_Rp.offset(Epoint as isize)).i,
                    );
                }
            }
        }
    } else if strcasecmp(
        mode,
        b"retarded\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_32347: {
            alpha = Port_rcadd(
                Real_Ene,
                Port_rcmul(0.01f64 / eV2Hartree, Port_c(0.0f64, 1.0f64)),
            );
            weight = Port_c(0.0f64, 1.0f64);
        }
    } else if strcasecmp(mode, b"force\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_32350: {
            if *CGlobals::ON2_method_f.offset(Epoint as isize) == 1 as ::core::ffi::c_int {
                'port_c_scope_32353: {
                    alpha = Port_rcadd(
                        Trial_ChemP,
                        Port_crmul(
                            Port_c(0.0f64, 1.0f64),
                            (*CGlobals::ON2_zp_f.offset(Epoint as isize)).i / CGlobals::Beta,
                        ),
                    );
                    weight = Port_rcmul(
                        -2.0f64 * (*CGlobals::ON2_Rp_f.offset(Epoint as isize)).r / CGlobals::Beta,
                        alpha,
                    );
                }
            } else if *CGlobals::ON2_method_f.offset(Epoint as isize) == 2 as ::core::ffi::c_int {
                'port_c_scope_32356: {
                    alpha = Port_rcadd(
                        (*CGlobals::ON2_zp_f.offset(Epoint as isize)).r,
                        Port_crmul(
                            Port_c(0.0f64, 1.0f64),
                            (*CGlobals::ON2_zp_f.offset(Epoint as isize)).i,
                        ),
                    );
                    weight = Port_rcadd(
                        (*CGlobals::ON2_Rp_f.offset(Epoint as isize)).r,
                        Port_crmul(
                            Port_c(0.0f64, 1.0f64),
                            (*CGlobals::ON2_Rp_f.offset(Epoint as isize)).i,
                        ),
                    );
                }
            }
        }
    }
    Tp = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((Nmat + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Tp0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((Nmat + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    if (1 as ::core::ffi::c_int) < measure_time {
        'port_c_scope_32289: {
            printf(
                b"myid=%2d Epoint =%2d %10.5f %10.5f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                Epoint,
                Trial_ChemP,
                alpha.i,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut stime2);
    'port_c_scope_17110: {
        i = 0 as ::core::ffi::c_int;
        while i < TNZE {
            'port_c_scope_32244: {
                row = *conv_index_row.offset(i as isize);
                col = *conv_index_col.offset(i as isize);
                *(*conv_ind2.offset(row as isize)).offset(col as isize) = 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    dtime(&raw mut etime2);
    time1a0 = etime2 - stime2;
    dtime(&raw mut stime2);
    'port_c_scope_17114: {
        j = 0 as ::core::ffi::c_int;
        while j < Nmat {
            *Tp0.offset(j as isize) = 0 as ::core::ffi::c_int;
            j += 1;
        }
    }
    'port_c_scope_17115: {
        i = 0 as ::core::ffi::c_int;
        while i < TNZE {
            'port_c_scope_32136: {
                row = *conv_index_row.offset(i as isize);
                col = *conv_index_col.offset(i as isize);
                if *(*conv_ind2.offset(row as isize)).offset(col as isize)
                    == 1 as ::core::ffi::c_int
                {
                    'port_c_scope_32141: {
                        *(*conv_ind2.offset(row as isize)).offset(col as isize) =
                            -(*Tp0.offset(col as isize) + 1 as ::core::ffi::c_int);
                        let fresh20 = &raw mut *Tp0.offset(col as isize);
                        *fresh20 += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *Tp.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_17117: {
        j = 1 as ::core::ffi::c_int;
        while j <= Nmat {
            'port_c_scope_32094: {
                *Tp.offset(j as isize) = *Tp.offset((j - 1 as ::core::ffi::c_int) as isize)
                    + *Tp0.offset((j - 1 as ::core::ffi::c_int) as isize);
            }
            j += 1;
        }
    }
    TNZE2 = *Tp.offset(Nmat as isize);
    'port_c_scope_17119: {
        i = 0 as ::core::ffi::c_int;
        while i < TNZE {
            'port_c_scope_32011: {
                row = *conv_index_row.offset(i as isize);
                col = *conv_index_col.offset(i as isize);
                if *(*conv_ind2.offset(row as isize)).offset(col as isize) < 0 as ::core::ffi::c_int
                {
                    'port_c_scope_32016: {
                        *(*conv_ind2.offset(row as isize)).offset(col as isize) =
                            -*(*conv_ind2.offset(row as isize)).offset(col as isize)
                                - 1 as ::core::ffi::c_int
                                + *Tp.offset(col as isize);
                    }
                }
            }
            i += 1;
        }
    }
    Tx = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(TNZE2 as size_t))
        as *mut dcomplex;
    Ti = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(TNZE2 as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_17122: {
        i = 0 as ::core::ffi::c_int;
        while i < TNZE2 {
            *Tx.offset(i as isize) = Port_c(0.0f64, 0.0f64);
            i += 1;
        }
    }
    dtime(&raw mut etime2);
    time1a1 = etime2 - stime2;
    dtime(&raw mut stime2);
    'port_c_scope_17126: {
        i = 0 as ::core::ffi::c_int;
        while i < TNZE {
            'port_c_scope_31851: {
                row = *conv_index_row.offset(i as isize);
                col = *conv_index_col.offset(i as isize);
                k = *(*conv_ind2.offset(row as isize)).offset(col as isize);
                *Ti.offset(k as isize) = row;
                *Tx.offset(k as isize) = Port_cadd(
                    *Tx.offset(k as isize),
                    Port_crsub(
                        Port_crmul(alpha, *Sall.offset(i as isize)),
                        *(*Hall.offset(spin as isize)).offset(i as isize),
                    ),
                );
            }
            i += 1;
        }
    }
    dtime(&raw mut etime2);
    time1a2 = etime2 - stime2;
    CGlobals::invp = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_17130: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_31794: {
                j = *(*CGlobals::Index_BC.offset(nl as isize)).offset(i as isize);
                *CGlobals::invp.offset(j as isize) = i;
            }
            i += 1;
        }
    }
    dtime(&raw mut etime1);
    time1a = etime1 - stime1;
    dtime(&raw mut stime1);
    CGlobals::Bnum[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(nl as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    CGlobals::Bnum[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(nl as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    CGlobals::Cnum = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(nl as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    CGlobals::Bi[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(nl as size_t),
    )
        as *mut *mut *mut *mut ::core::ffi::c_int;
    CGlobals::Bi[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(nl as size_t),
    )
        as *mut *mut *mut *mut ::core::ffi::c_int;
    CGlobals::Ci = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(nl as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_int;
    CGlobals::Bx[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    CGlobals::Bx[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    CGlobals::Cx = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    CGlobals::IBx[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    CGlobals::IBx[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    CGlobals::ICx = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17147: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_29710: {
                let fresh21 =
                    &raw mut *CGlobals::Bnum[0 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                let fresh22 =
                    &raw mut *CGlobals::Bnum[1 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                let fresh23 = &raw mut *CGlobals::Cnum.offset(n as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                let fresh24 =
                    &raw mut *CGlobals::Bi[0 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut ::core::ffi::c_int;
                let fresh25 =
                    &raw mut *CGlobals::Bi[1 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut ::core::ffi::c_int;
                let fresh26 = &raw mut *CGlobals::Ci.offset(n as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut ::core::ffi::c_int;
                let fresh27 =
                    &raw mut *CGlobals::Bx[0 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh27 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut dcomplex;
                let fresh28 =
                    &raw mut *CGlobals::Bx[1 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut dcomplex;
                let fresh29 = &raw mut *CGlobals::Cx.offset(n as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut dcomplex;
                let fresh30 =
                    &raw mut *CGlobals::IBx[0 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut dcomplex;
                let fresh31 =
                    &raw mut *CGlobals::IBx[1 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut dcomplex;
                let fresh32 = &raw mut *CGlobals::ICx.offset(n as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(mp as size_t),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_29723: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_29731: {
                            let fresh33 = &raw mut *(*CGlobals::Bnum
                                [0 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh33 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                            - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                            let fresh34 = &raw mut *(*CGlobals::Bnum
                                [1 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh34 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                            - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                            let fresh35 =
                                &raw mut *(*CGlobals::Cnum.offset(n as isize)).offset(m as isize);
                            *fresh35 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                            - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                            let fresh36 = &raw mut *(*CGlobals::Bi
                                [0 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh36 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                            - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            let fresh37 = &raw mut *(*CGlobals::Bi
                                [1 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh37 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                            - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            let fresh38 =
                                &raw mut *(*CGlobals::Ci.offset(n as isize)).offset(m as isize);
                            *fresh38 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                            - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            let fresh39 = &raw mut *(*CGlobals::Bx
                                [0 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh39 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                        - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            let fresh40 = &raw mut *(*CGlobals::Bx
                                [1 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh40 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                        - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            let fresh41 =
                                &raw mut *(*CGlobals::Cx.offset(n as isize)).offset(m as isize);
                            *fresh41 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                        - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            let fresh42 = &raw mut *(*CGlobals::IBx
                                [0 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh42 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                        - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            let fresh43 = &raw mut *(*CGlobals::IBx
                                [1 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh43 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                        - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            let fresh44 =
                                &raw mut *(*CGlobals::ICx.offset(n as isize)).offset(m as isize);
                            *fresh44 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                                    (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                        - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_29744: {
                                i = *(*CGlobals::SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                {
                                    'port_c_scope_29748: {
                                        i1 = *(*CGlobals::Index_BC.offset(n as isize))
                                            .offset(i as isize);
                                        nb0 = 0 as ::core::ffi::c_int;
                                        nb1 = 0 as ::core::ffi::c_int;
                                        nc = 0 as ::core::ffi::c_int;
                                        'port_c_scope_29753: {
                                            j = *Tp.offset(i1 as isize);
                                            while j < *Tp
                                                .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                            {
                                                'port_c_scope_30692: {
                                                    j1 = *CGlobals::invp
                                                        .offset(*Ti.offset(j as isize) as isize);
                                                    if *(*CGlobals::SindB.offset(n as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m) as isize,
                                                        )
                                                        <= j1
                                                        && j1
                                                            <= *(*CGlobals::EindB
                                                                .offset(n as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m)
                                                                    as isize,
                                                            )
                                                    {
                                                        nb0 += 1;
                                                    } else if *(*CGlobals::SindB.offset(n as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m
                                                                + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        )
                                                        <= j1
                                                        && j1
                                                            <= *(*CGlobals::EindB
                                                                .offset(n as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                    {
                                                        nb1 += 1;
                                                    } else if *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize)
                                                        <= j1
                                                        && j1
                                                            <= *(*CGlobals::EindC
                                                                .offset(n as isize))
                                                            .offset(m as isize)
                                                    {
                                                        nc += 1;
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                        *(*(*CGlobals::Bnum[0 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        ) = nb0;
                                        *(*(*CGlobals::Bnum[1 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        ) = nb1;
                                        *(*(*CGlobals::Cnum.offset(n as isize))
                                            .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        ) = nc;
                                        let fresh45 = &raw mut *(*(*CGlobals::Bi
                                            [0 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh45 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(nb0 as size_t),
                                        )
                                            as *mut ::core::ffi::c_int;
                                        let fresh46 = &raw mut *(*(*CGlobals::Bi
                                            [1 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh46 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(nb1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_int;
                                        let fresh47 = &raw mut *(*(*CGlobals::Ci
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh47 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(nc as size_t),
                                        )
                                            as *mut ::core::ffi::c_int;
                                        let fresh48 = &raw mut *(*(*CGlobals::Bx
                                            [0 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh48 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(nb0 as size_t),
                                        )
                                            as *mut dcomplex;
                                        let fresh49 = &raw mut *(*(*CGlobals::Bx
                                            [1 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh49 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(nb1 as size_t),
                                        )
                                            as *mut dcomplex;
                                        let fresh50 = &raw mut *(*(*CGlobals::Cx
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh50 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(nc as size_t),
                                        )
                                            as *mut dcomplex;
                                        let fresh51 = &raw mut *(*(*CGlobals::IBx
                                            [0 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh51 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(nb0 as size_t),
                                        )
                                            as *mut dcomplex;
                                        let fresh52 = &raw mut *(*(*CGlobals::IBx
                                            [1 as ::core::ffi::c_int as usize]
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh52 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(nb1 as size_t),
                                        )
                                            as *mut dcomplex;
                                        let fresh53 = &raw mut *(*(*CGlobals::ICx
                                            .offset(n as isize))
                                        .offset(m as isize))
                                        .offset(
                                            (i - *(*CGlobals::SindC.offset(n as isize))
                                                .offset(m as isize))
                                                as isize,
                                        );
                                        *fresh53 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(nc as size_t),
                                        )
                                            as *mut dcomplex;
                                        'port_c_scope_29766: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < nb0 {
                                                *(*(*(*CGlobals::IBx
                                                    [0 as ::core::ffi::c_int as usize]
                                                    .offset(n as isize))
                                                .offset(m as isize))
                                                .offset(
                                                    (i - *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize))
                                                        as isize,
                                                ))
                                                .offset(k as isize) = Port_c(0.0f64, 0.0f64);
                                                k += 1;
                                            }
                                        }
                                        'port_c_scope_29767: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < nb1 {
                                                *(*(*(*CGlobals::IBx
                                                    [1 as ::core::ffi::c_int as usize]
                                                    .offset(n as isize))
                                                .offset(m as isize))
                                                .offset(
                                                    (i - *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize))
                                                        as isize,
                                                ))
                                                .offset(k as isize) = Port_c(0.0f64, 0.0f64);
                                                k += 1;
                                            }
                                        }
                                        'port_c_scope_29768: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < nc {
                                                *(*(*(*CGlobals::ICx.offset(n as isize))
                                                    .offset(m as isize))
                                                .offset(
                                                    (i - *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize))
                                                        as isize,
                                                ))
                                                .offset(k as isize) = Port_c(0.0f64, 0.0f64);
                                                k += 1;
                                            }
                                        }
                                        nb0 = 0 as ::core::ffi::c_int;
                                        nb1 = 0 as ::core::ffi::c_int;
                                        nc = 0 as ::core::ffi::c_int;
                                        'port_c_scope_29772: {
                                            j = *Tp.offset(i1 as isize);
                                            while j < *Tp
                                                .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                            {
                                                'port_c_scope_29776: {
                                                    j1 = *CGlobals::invp
                                                        .offset(*Ti.offset(j as isize) as isize);
                                                    i2 = i - *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize);
                                                    if *(*CGlobals::SindB.offset(n as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m) as isize,
                                                        )
                                                        <= j1
                                                        && j1
                                                            <= *(*CGlobals::EindB
                                                                .offset(n as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m)
                                                                    as isize,
                                                            )
                                                    {
                                                        'port_c_scope_29781: {
                                                            *(*(*(*CGlobals::Bi[0
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(nb0 as isize) = j1
                                                                - *(*CGlobals::SindB
                                                                    .offset(n as isize))
                                                                .offset(
                                                                    (2 as ::core::ffi::c_int * m)
                                                                        as isize,
                                                                );
                                                            *(*(*(*CGlobals::Bx[0
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(nb0 as isize) =
                                                                *Tx.offset(j as isize);
                                                            nb0 += 1;
                                                        }
                                                    } else if *(*CGlobals::SindB.offset(n as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m
                                                                + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        )
                                                        <= j1
                                                        && j1
                                                            <= *(*CGlobals::EindB
                                                                .offset(n as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                    {
                                                        'port_c_scope_29784: {
                                                            *(*(*(*CGlobals::Bi[1
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(nb1 as isize) = j1
                                                                - *(*CGlobals::SindB
                                                                    .offset(n as isize))
                                                                .offset(
                                                                    (2 as ::core::ffi::c_int * m
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                );
                                                            *(*(*(*CGlobals::Bx[1
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(nb1 as isize) =
                                                                *Tx.offset(j as isize);
                                                            nb1 += 1;
                                                        }
                                                    } else if *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize)
                                                        <= j1
                                                        && j1
                                                            <= *(*CGlobals::EindC
                                                                .offset(n as isize))
                                                            .offset(m as isize)
                                                    {
                                                        'port_c_scope_29787: {
                                                            *(*(*(*CGlobals::Ci
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(nc as isize) = j1
                                                                - *(*CGlobals::SindC
                                                                    .offset(n as isize))
                                                                .offset(m as isize);
                                                            *(*(*(*CGlobals::Cx
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(nc as isize) =
                                                                *Tx.offset(j as isize);
                                                            nc += 1;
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
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    dtime(&raw mut etime1);
    time1b = etime1 - stime1;
    CGlobals::Anum = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(mpmax as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    CGlobals::Ai = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(mpmax as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    CGlobals::Ax = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(mpmax as size_t),
    ) as *mut *mut *mut dcomplex;
    CGlobals::IAx = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(mpmax as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_17154: {
        m = 0 as ::core::ffi::c_int;
        while m < mpmax {
            'port_c_scope_29204: {
                nsa = *(*CGlobals::EindB.offset(0 as ::core::ffi::c_int as isize))
                    .offset(m as isize)
                    - *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                        .offset(m as isize)
                    + 1 as ::core::ffi::c_int;
                let fresh54 = &raw mut *CGlobals::Anum.offset(m as isize);
                *fresh54 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(nsa as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh55 = &raw mut *CGlobals::Ai.offset(m as isize);
                *fresh55 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(nsa as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                let fresh56 = &raw mut *CGlobals::Ax.offset(m as isize);
                *fresh56 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(nsa as size_t),
                ) as *mut *mut dcomplex;
                let fresh57 = &raw mut *CGlobals::IAx.offset(m as isize);
                *fresh57 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(nsa as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_29210: {
                    i = *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                        .offset(m as isize);
                    while i
                        <= *(*CGlobals::EindB.offset(0 as ::core::ffi::c_int as isize))
                            .offset(m as isize)
                    {
                        'port_c_scope_29214: {
                            i1 = *(*CGlobals::Index_BC.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize);
                            i2 = i - *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                                .offset(m as isize);
                            numa = 0 as ::core::ffi::c_int;
                            'port_c_scope_29218: {
                                j = *Tp.offset(i1 as isize);
                                while j < *Tp.offset((i1 + 1 as ::core::ffi::c_int) as isize) {
                                    'port_c_scope_29447: {
                                        j1 =
                                            *CGlobals::invp.offset(*Ti.offset(j as isize) as isize);
                                        if *(*CGlobals::SindB
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize)
                                            <= j1
                                            && j1
                                                <= *(*CGlobals::EindB
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(m as isize)
                                        {
                                            numa += 1;
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            *(*CGlobals::Anum.offset(m as isize)).offset(i2 as isize) = numa;
                            let fresh58 =
                                &raw mut *(*CGlobals::Ai.offset(m as isize)).offset(i2 as isize);
                            *fresh58 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(numa as size_t),
                            ) as *mut ::core::ffi::c_int;
                            let fresh59 =
                                &raw mut *(*CGlobals::Ax.offset(m as isize)).offset(i2 as isize);
                            *fresh59 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(numa as size_t),
                            ) as *mut dcomplex;
                            let fresh60 =
                                &raw mut *(*CGlobals::IAx.offset(m as isize)).offset(i2 as isize);
                            *fresh60 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(numa as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_29223: {
                                k = 0 as ::core::ffi::c_int;
                                while k < numa {
                                    *(*(*CGlobals::IAx.offset(m as isize)).offset(i2 as isize))
                                        .offset(k as isize) = Port_c(0.0f64, 0.0f64);
                                    k += 1;
                                }
                            }
                            numa = 0 as ::core::ffi::c_int;
                            'port_c_scope_29225: {
                                j = *Tp.offset(i1 as isize);
                                while j < *Tp.offset((i1 + 1 as ::core::ffi::c_int) as isize) {
                                    'port_c_scope_29229: {
                                        j1 =
                                            *CGlobals::invp.offset(*Ti.offset(j as isize) as isize);
                                        if *(*CGlobals::SindB
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize)
                                            <= j1
                                            && j1
                                                <= *(*CGlobals::EindB
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(m as isize)
                                        {
                                            'port_c_scope_29233: {
                                                *(*(*CGlobals::Ai.offset(m as isize))
                                                    .offset(i2 as isize))
                                                .offset(numa as isize) = j1
                                                    - *(*CGlobals::SindB
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(m as isize);
                                                *(*(*CGlobals::Ax.offset(m as isize))
                                                    .offset(i2 as isize))
                                                .offset(numa as isize) = *Tx.offset(j as isize);
                                                numa += 1;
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
            m += 1;
        }
    }
    mp = mpmax;
    n = 0 as ::core::ffi::c_int;
    max_nsa = 0 as ::core::ffi::c_int;
    'port_c_scope_17158: {
        m = 0 as ::core::ffi::c_int;
        while m < mp {
            'port_c_scope_29145: {
                nsa = *(*CGlobals::EindB.offset(n as isize)).offset(m as isize)
                    - *(*CGlobals::SindB.offset(n as isize)).offset(m as isize)
                    + 1 as ::core::ffi::c_int;
                if max_nsa < nsa {
                    max_nsa = nsa;
                }
            }
            m += 1;
        }
    }
    CGlobals::IA0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(max_nsa as size_t)
            .wrapping_mul(max_nsa as size_t),
    ) as *mut dcomplex;
    CGlobals::IA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(mp as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17161: {
        m = 0 as ::core::ffi::c_int;
        while m < mp {
            'port_c_scope_29028: {
                nsa = *(*CGlobals::EindB.offset(n as isize)).offset(m as isize)
                    - *(*CGlobals::SindB.offset(n as isize)).offset(m as isize)
                    + 1 as ::core::ffi::c_int;
                let fresh61 = &raw mut *CGlobals::IA.offset(m as isize);
                *fresh61 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(2 as size_t)
                        .wrapping_mul(nsa as size_t)
                        .wrapping_mul(nsa as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_29031: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 2 as ::core::ffi::c_int * nsa * nsa {
                        *(*CGlobals::IA.offset(m as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    mp = mpmax;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_17164: {
        m = myid2;
        while m < mp {
            'port_c_scope_28559: {
                nsa = *(*CGlobals::EindB.offset(n as isize)).offset(m as isize)
                    - *(*CGlobals::SindB.offset(n as isize)).offset(m as isize)
                    + 1 as ::core::ffi::c_int;
                'port_c_scope_28561: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nsa {
                        'port_c_scope_28930: {
                            'port_c_scope_28931: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nsa {
                                    'port_c_scope_28935: {
                                        (*CGlobals::IA0.offset((nsa * j + i) as isize)).r = 0.0f64;
                                        (*CGlobals::IA0.offset((nsa * j + i) as isize)).i = 0.0f64;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_28562: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nsa {
                        'port_c_scope_28820: {
                            'port_c_scope_28821: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *(*CGlobals::Anum.offset(m as isize)).offset(i as isize) {
                                    'port_c_scope_28825: {
                                        j2 = *(*(*CGlobals::Ai.offset(m as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        (*CGlobals::IA0.offset((nsa * j2 + i) as isize)).r =
                                            (*(*(*CGlobals::Ax.offset(m as isize))
                                                .offset(i as isize))
                                            .offset(j as isize))
                                            .r;
                                        (*CGlobals::IA0.offset((nsa * j2 + i) as isize)).i =
                                            (*(*(*CGlobals::Ax.offset(m as isize))
                                                .offset(i as isize))
                                            .offset(j as isize))
                                            .i;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                dtime(&raw mut stime1);
                if (0 as ::core::ffi::c_int) < nsa {
                    Lapack_LU_Zinverse(nsa, CGlobals::IA0);
                }
                dtime(&raw mut etime1);
                time1c += etime1 - stime1;
                'port_c_scope_28567: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nsa {
                        'port_c_scope_28696: {
                            'port_c_scope_28697: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nsa {
                                    'port_c_scope_28701: {
                                        *(*CGlobals::IA.offset(m as isize)).offset(
                                            (2 as ::core::ffi::c_int * nsa * j
                                                + 2 as ::core::ffi::c_int * i)
                                                as isize,
                                        ) = (*CGlobals::IA0.offset((nsa * j + i) as isize)).r;
                                        *(*CGlobals::IA.offset(m as isize)).offset(
                                            (2 as ::core::ffi::c_int * nsa * j
                                                + 2 as ::core::ffi::c_int * i
                                                + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) = (*CGlobals::IA0.offset((nsa * j + i) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_28568: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *(*CGlobals::EindB.offset(n as isize)).offset(m as isize)
                        - *(*CGlobals::SindB.offset(n as isize)).offset(m as isize)
                        + 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_28572: {
                            'port_c_scope_28573: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *(*CGlobals::Anum.offset(m as isize)).offset(i as isize) {
                                    'port_c_scope_28577: {
                                        j2 = *(*(*CGlobals::Ai.offset(m as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        *(*(*CGlobals::IAx.offset(m as isize))
                                            .offset(i as isize))
                                        .offset(j as isize) = Port_rcadd(
                                            (*CGlobals::IA0.offset((nsa * j2 + i) as isize)).r,
                                            Port_crmul(
                                                Port_c(0.0f64, 1.0f64),
                                                (*CGlobals::IA0.offset((nsa * j2 + i) as isize)).i,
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
            }
            m += numprocs2;
        }
    }
    dtime(&raw mut stime1);
    if (1 as ::core::ffi::c_int) < numprocs2 {
        'port_c_scope_28467: {
            'port_c_scope_28468: {
                m = 0 as ::core::ffi::c_int;
                while m < mp {
                    'port_c_scope_28472: {
                        nsa = *(*CGlobals::EindB.offset(n as isize)).offset(m as isize)
                            - *(*CGlobals::SindB.offset(n as isize)).offset(m as isize)
                            + 1 as ::core::ffi::c_int;
                        ID = m % numprocs2;
                        MPI_Bcast(
                            (*CGlobals::IA.offset(m as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            nsa * nsa * 2 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            ID,
                            MPI_Comm,
                        );
                    }
                    m += 1;
                }
            }
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    CGlobals::IS =
        malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t))
            as *mut *mut *mut dcomplex;
    'port_c_scope_17169: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_28319: {
                let fresh62 = &raw mut *CGlobals::IS.offset(n as isize);
                *fresh62 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(mp as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28321: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_28329: {
                            nsa = *(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                + 1 as ::core::ffi::c_int;
                            let fresh63 =
                                &raw mut *(*CGlobals::IS.offset(n as isize)).offset(m as isize);
                            *fresh63 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(nsa as size_t)
                                    .wrapping_mul(nsa as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28332: {
                                i = 0 as ::core::ffi::c_int;
                                while i < nsa * nsa {
                                    *(*(*CGlobals::IS.offset(n as isize)).offset(m as isize))
                                        .offset(i as isize) = Complex(0.0f64, 0.0f64);
                                    i += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    max_nsc = 0 as ::core::ffi::c_int;
    'port_c_scope_17172: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_28244: {
                'port_c_scope_28245: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_28253: {
                            nsc = *(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                + 1 as ::core::ffi::c_int;
                            if max_nsc < nsc {
                                max_nsc = nsc;
                            }
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    max_nsb = 0 as ::core::ffi::c_int;
    'port_c_scope_17175: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_28118: {
                'port_c_scope_28119: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_28127: {
                            nsb = *(*CGlobals::EindB.offset(n as isize))
                                .offset((2 as ::core::ffi::c_int * m) as isize)
                                - *(*CGlobals::SindB.offset(n as isize))
                                    .offset((2 as ::core::ffi::c_int * m) as isize)
                                + 1 as ::core::ffi::c_int;
                            if max_nsb < nsb {
                                max_nsb = nsb;
                            }
                            nsb = *(*CGlobals::EindB.offset(n as isize)).offset(
                                (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int) as isize,
                            ) - *(*CGlobals::SindB.offset(n as isize)).offset(
                                (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int) as isize,
                            ) + 1 as ::core::ffi::c_int;
                            if max_nsb < nsb {
                                max_nsb = nsb;
                            }
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    CGlobals::ISTmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(max_nsc as size_t)
            .wrapping_mul(max_nsc as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::VvecTmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(max_nsc as size_t)
            .wrapping_mul(Nmat as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::Vvec =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(max_nsc as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_17179: {
        i = 0 as ::core::ffi::c_int;
        while i < max_nsc {
            'port_c_scope_28043: {
                let fresh64 = &raw mut *CGlobals::Vvec.offset(i as isize);
                *fresh64 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Nmat as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    CGlobals::Vvec2 =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(Nmat as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_17181: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_28004: {
                let fresh65 = &raw mut *CGlobals::Vvec2.offset(i as isize);
                *fresh65 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(max_nsc as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    CGlobals::Lvec[0 as ::core::ffi::c_int as usize] =
        malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t))
            as *mut *mut *mut dcomplex;
    'port_c_scope_17184: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_27857: {
                let fresh66 =
                    &raw mut *CGlobals::Lvec[0 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh66 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(mp as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_27859: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_27867: {
                            kk = (*(*CGlobals::EindB.offset(n as isize))
                                .offset((2 as ::core::ffi::c_int * m) as isize)
                                - *(*CGlobals::SindB.offset(n as isize))
                                    .offset((2 as ::core::ffi::c_int * m) as isize)
                                + 1 as ::core::ffi::c_int)
                                * (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                    - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                    + 1 as ::core::ffi::c_int);
                            let fresh67 = &raw mut *(*CGlobals::Lvec
                                [0 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh67 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(kk as size_t),
                            ) as *mut dcomplex;
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    CGlobals::Lvec[1 as ::core::ffi::c_int as usize] =
        malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(nl as size_t))
            as *mut *mut *mut dcomplex;
    'port_c_scope_17187: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_27705: {
                let fresh68 =
                    &raw mut *CGlobals::Lvec[1 as ::core::ffi::c_int as usize].offset(n as isize);
                *fresh68 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(mp as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_27707: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_27715: {
                            kk = (*(*CGlobals::EindB.offset(n as isize)).offset(
                                (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int) as isize,
                            ) - *(*CGlobals::SindB.offset(n as isize)).offset(
                                (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int) as isize,
                            ) + 1 as ::core::ffi::c_int)
                                * (*(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                    - *(*CGlobals::SindC.offset(n as isize)).offset(m as isize)
                                    + 1 as ::core::ffi::c_int);
                            let fresh69 = &raw mut *(*CGlobals::Lvec
                                [1 as ::core::ffi::c_int as usize]
                                .offset(n as isize))
                            .offset(m as isize);
                            *fresh69 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(kk as size_t),
                            ) as *mut dcomplex;
                        }
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    CGlobals::Q0 =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(max_nsc as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_17189: {
        i = 0 as ::core::ffi::c_int;
        while i < max_nsc {
            'port_c_scope_27666: {
                let fresh70 = &raw mut *CGlobals::Q0.offset(i as isize);
                *fresh70 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(max_nsc as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    CGlobals::Q1 =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(max_nsc as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_17191: {
        i = 0 as ::core::ffi::c_int;
        while i < max_nsc {
            'port_c_scope_27627: {
                let fresh71 = &raw mut *CGlobals::Q1.offset(i as isize);
                *fresh71 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(max_nsc as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(max_nsc as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(max_nsc as size_t),
    ) as *mut ::core::ffi::c_int;
    Row2ID = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut ::core::ffi::c_int;
    dtime(&raw mut etime1);
    time1d = etime1 - stime1;
    dtime(&raw mut etime);
    time1 = etime - stime;
    mp = mpmax / 2 as ::core::ffi::c_int;
    m2 = 1 as ::core::ffi::c_int;
    'port_c_scope_17201: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < nl {
            'port_c_scope_20550: {
                dtime(&raw mut stime);
                'port_c_scope_20552: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mpmax / 2 as ::core::ffi::c_int {
                        'port_c_scope_26947: {
                            'port_c_scope_26948: {
                                m0 = 0 as ::core::ffi::c_int;
                                while m0 < 2 as ::core::ffi::c_int {
                                    'port_c_scope_26952: {
                                        nsa = *(*CGlobals::EindB
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((2 as ::core::ffi::c_int * m + m0) as isize)
                                            - *(*CGlobals::SindB
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset((2 as ::core::ffi::c_int * m + m0) as isize)
                                            + 1 as ::core::ffi::c_int;
                                        m3 = (2 as ::core::ffi::c_int * m + m0)
                                            / (m2 * 2 as ::core::ffi::c_int);
                                        m4 = (2 as ::core::ffi::c_int * m + m0) / m2
                                            % 2 as ::core::ffi::c_int;
                                        nsc = *(*CGlobals::EindC.offset(n1 as isize))
                                            .offset(m3 as isize)
                                            - *(*CGlobals::SindC.offset(n1 as isize))
                                                .offset(m3 as isize)
                                            + 1 as ::core::ffi::c_int;
                                        if numprocs2 <= nsc {
                                            'port_c_scope_27286: {
                                                av_num = nsc as ::core::ffi::c_double
                                                    / numprocs2 as ::core::ffi::c_double;
                                                'port_c_scope_27351: {
                                                    ID = 0 as ::core::ffi::c_int;
                                                    while ID < numprocs2 {
                                                        'port_c_scope_27375: {
                                                            *is1.offset(ID as isize) = ((av_num
                                                                + 1.0e-12f64)
                                                                * ID as ::core::ffi::c_double)
                                                                as ::core::ffi::c_int;
                                                            *ie1.offset(ID as isize) = ((av_num
                                                                + 1.0e-12f64)
                                                                * (ID + 1 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_double)
                                                                as ::core::ffi::c_int
                                                                - 1 as ::core::ffi::c_int;
                                                        }
                                                        ID += 1;
                                                    }
                                                }
                                                *is1.offset(0 as ::core::ffi::c_int as isize) =
                                                    0 as ::core::ffi::c_int;
                                                *ie1.offset(
                                                    (numprocs2 - 1 as ::core::ffi::c_int) as isize,
                                                ) = nsc - 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_27287: {
                                                'port_c_scope_27288: {
                                                    ID = 0 as ::core::ffi::c_int;
                                                    while ID < nsc {
                                                        'port_c_scope_27323: {
                                                            *is1.offset(ID as isize) = ID;
                                                            *ie1.offset(ID as isize) = ID;
                                                        }
                                                        ID += 1;
                                                    }
                                                }
                                                'port_c_scope_27289: {
                                                    ID = nsc;
                                                    while ID < numprocs2 {
                                                        'port_c_scope_27293: {
                                                            *is1.offset(ID as isize) =
                                                                0 as ::core::ffi::c_int;
                                                            *ie1.offset(ID as isize) =
                                                                -(1 as ::core::ffi::c_int);
                                                        }
                                                        ID += 1;
                                                    }
                                                }
                                            }
                                        }
                                        crate::port_openmp::parallel(&|| {
                                            // Original C1856 private bindings; the join precedes the original continuation.
                                            let mut OMPID: ::core::ffi::c_int = 0;
                                            let mut Nthrds: ::core::ffi::c_int = 0;
                                            let mut Nprocs: ::core::ffi::c_int = 0;
                                            let mut j: ::core::ffi::c_int = 0;
                                            let mut i: ::core::ffi::c_int = 0;
                                            let mut k: ::core::ffi::c_int = 0;
                                            let mut k1: ::core::ffi::c_int = 0;
                                            let mut k2: ::core::ffi::c_int = 0;
                                            'port_c_scope_26958: {
                                                let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
                                                let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
                                                OMPID = omp_get_thread_num();
                                                Nthrds = omp_get_num_threads();
                                                Nprocs = omp_get_num_procs();
                                                'port_c_scope_26963: {
                                                    j = *is1.offset(myid2 as isize) + OMPID;
                                                    while j <= *ie1.offset(myid2 as isize) {
                                                        'port_c_scope_26967: {
                                                            'port_c_scope_26968: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < nsa {
                                                                    'port_c_scope_26972: {
                                                                        csum1 =
                                                                            Port_c(0.0f64, 0.0f64);
                                                                        'port_c_scope_26974: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k < *(*(*CGlobals::Bnum
                                                                            [m4 as usize]
                                                                            .offset(n1 as isize))
                                                                        .offset(m3 as isize))
                                                                        .offset(j as isize)
                                                                        {
                                                                            'port_c_scope_27008: {
                                                                                k1 = *(*(*(*CGlobals::Bi[m4 as usize].offset(n1 as isize))
                                                                                    .offset(m3 as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize)
                                                                                    + *(*CGlobals::SindB.offset(n1 as isize))
                                                                                        .offset((2 as ::core::ffi::c_int * m3 + m4) as isize);
                                                                                k2 = k1
                                                                                    - *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset((2 as ::core::ffi::c_int * m + m0) as isize);
                                                                                if *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((2 as ::core::ffi::c_int * m + m0) as isize) <= k1
                                                                                    && k1
                                                                                        <= *(*CGlobals::EindB.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset((2 as ::core::ffi::c_int * m + m0) as isize)
                                                                                {
                                                                                    'port_c_scope_27013: {
                                                                                        ctmp1 = Port_rcadd(
                                                                                            *(*CGlobals::IA.offset((2 as ::core::ffi::c_int * m + m0) as isize))
                                                                                                .offset(
                                                                                                    (2 as ::core::ffi::c_int * nsa * k2
                                                                                                        + 2 as ::core::ffi::c_int * i) as isize,
                                                                                                ),
                                                                                            Port_crmul(
                                                                                                Port_c(0.0f64, 1.0f64),
                                                                                                *(*CGlobals::IA.offset((2 as ::core::ffi::c_int * m + m0) as isize))
                                                                                                    .offset(
                                                                                                        (2 as ::core::ffi::c_int * nsa * k2
                                                                                                            + 2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                                                                                            as isize,
                                                                                                    ),
                                                                                            ),
                                                                                        );
                                                                                        csum1 = Port_cadd(
                                                                                            csum1,
                                                                                            Port_cmul(
                                                                                                ctmp1,
                                                                                                *(*(*(*CGlobals::Bx[m4 as usize].offset(n1 as isize))
                                                                                                    .offset(m3 as isize))
                                                                                                    .offset(j as isize))
                                                                                                    .offset(k as isize),
                                                                                            ),
                                                                                        );
                                                                                    }
                                                                                }
                                                                            }
                                                                            k += 1;
                                                                        }
                                                                        }
                                                                        *(*CGlobals::Vvec.offset(j as isize))
                                                                        .offset(
                                                                        (*(*CGlobals::SindB.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            (2 as ::core::ffi::c_int
                                                                                * m
                                                                                + m0)
                                                                                as isize,
                                                                        ) + i)
                                                                            as isize,
                                                                    ) = csum1;
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        j += Nthrds;
                                                    }
                                                }
                                            }
                                        });
                                    }
                                    m0 += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                dtime(&raw mut etime);
                time2 += etime - stime;
                'port_c_scope_20555: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_20568: {
                            dtime(&raw mut stime);
                            dtime(&raw mut stime1);
                            nsc = *(*CGlobals::EindC.offset(n1 as isize)).offset(m as isize)
                                - *(*CGlobals::SindC.offset(n1 as isize)).offset(m as isize)
                                + 1 as ::core::ffi::c_int;
                            mp0 = m2;
                            if numprocs2 <= nsc {
                                'port_c_scope_26732: {
                                    av_num = nsc as ::core::ffi::c_double
                                        / numprocs2 as ::core::ffi::c_double;
                                    'port_c_scope_26797: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs2 {
                                            'port_c_scope_26821: {
                                                *is1.offset(ID as isize) = ((av_num + 1.0e-12f64)
                                                    * ID as ::core::ffi::c_double)
                                                    as ::core::ffi::c_int;
                                                *ie1.offset(ID as isize) = ((av_num + 1.0e-12f64)
                                                    * (ID + 1 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_double)
                                                    as ::core::ffi::c_int
                                                    - 1 as ::core::ffi::c_int;
                                            }
                                            ID += 1;
                                        }
                                    }
                                    *is1.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    *ie1.offset((numprocs2 - 1 as ::core::ffi::c_int) as isize) =
                                        nsc - 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_26733: {
                                    'port_c_scope_26734: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < nsc {
                                            'port_c_scope_26769: {
                                                *is1.offset(ID as isize) = ID;
                                                *ie1.offset(ID as isize) = ID;
                                            }
                                            ID += 1;
                                        }
                                    }
                                    'port_c_scope_26735: {
                                        ID = nsc;
                                        while ID < numprocs2 {
                                            'port_c_scope_26739: {
                                                *is1.offset(ID as isize) = 0 as ::core::ffi::c_int;
                                                *ie1.offset(ID as isize) =
                                                    -(1 as ::core::ffi::c_int);
                                            }
                                            ID += 1;
                                        }
                                    }
                                }
                            }
                            dtime(&raw mut etime1);
                            time31 += etime1 - stime1;
                            dtime(&raw mut stime2);
                            'port_c_scope_20577: {
                                n2 = 0 as ::core::ffi::c_int;
                                while n2 < n1 {
                                    'port_c_scope_25384: {
                                        'port_c_scope_25385: {
                                            m1 = 0 as ::core::ffi::c_int;
                                            while m1 < mp0 {
                                                'port_c_scope_25393: {
                                                    mm = mp0 * m + m1;
                                                    dtime(&raw mut stime1);
                                                    nsr = *(*CGlobals::EindC.offset(n2 as isize))
                                                        .offset(mm as isize)
                                                        - *(*CGlobals::SindC.offset(n2 as isize))
                                                            .offset(mm as isize)
                                                        + 1 as ::core::ffi::c_int;
                                                    {
                                                        // Original shared locals written by C1963: same-name raw views of their storage.
                                                        let numop1 = &raw mut numop1;
                                                        crate::port_openmp::parallel(&|| {
                                                            // Original C1963 private bindings; the join precedes the original continuation.
                                                            let mut OMPID: ::core::ffi::c_int = 0;
                                                            let mut Nthrds: ::core::ffi::c_int = 0;
                                                            let mut Nprocs: ::core::ffi::c_int = 0;
                                                            let mut j: ::core::ffi::c_int = 0;
                                                            let mut i: ::core::ffi::c_int = 0;
                                                            let mut k: ::core::ffi::c_int = 0;
                                                            let mut k1: ::core::ffi::c_int = 0;
                                                            let mut m5: ::core::ffi::c_int = 0;
                                                            let mut l: ::core::ffi::c_int = 0;
                                                            let mut m3: ::core::ffi::c_int = 0;
                                                            let mut m4: ::core::ffi::c_int = 0;
                                                            let mut numop0: ::core::ffi::c_double =
                                                                0.;
                                                            'port_c_scope_25397: {
                                                                let mut csum1: dcomplex =
                                                                    dcomplex { r: 0., i: 0. };
                                                                numop0 = 0.0f64;
                                                                OMPID = omp_get_thread_num();
                                                                Nthrds = omp_get_num_threads();
                                                                Nprocs = omp_get_num_procs();
                                                                'port_c_scope_26024: {
                                                                    j = *is1.offset(myid2 as isize)
                                                                        + OMPID;
                                                                    while j
                                                                        <= *ie1
                                                                            .offset(myid2 as isize)
                                                                    {
                                                                        'port_c_scope_26033: {
                                                                            'port_c_scope_26034: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < nsr {
                                                                                    'port_c_scope_26161: {
                                                                                        csum1 = Port_c(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                        'port_c_scope_26163: {
                                                                                            k = 0 as ::core::ffi::c_int;
                                                                                            while k
                                                                                        < *(*(*CGlobals::Bnum[0 as ::core::ffi::c_int as usize]
                                                                                            .offset(n2 as isize))
                                                                                            .offset(mm as isize))
                                                                                            .offset(i as isize)
                                                                                    {
                                                                                        'port_c_scope_26500: {
                                                                                            k1 = *(*CGlobals::SindB.offset(n2 as isize))
                                                                                                .offset((2 as ::core::ffi::c_int * mm) as isize)
                                                                                                + *(*(*(*CGlobals::Bi[0 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n2 as isize))
                                                                                                    .offset(mm as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(k as isize);
                                                                                            csum1 = Port_cadd(
                                                                                                csum1,
                                                                                                Port_cmul(
                                                                                                    *(*(*(*CGlobals::Bx[0 as ::core::ffi::c_int as usize]
                                                                                                        .offset(n2 as isize))
                                                                                                        .offset(mm as isize))
                                                                                                        .offset(i as isize))
                                                                                                        .offset(k as isize),
                                                                                                    *(*CGlobals::Vvec.offset(j as isize)).offset(k1 as isize),
                                                                                                ),
                                                                                            );
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                        }
                                                                                        numop0
                                                                                    += *(*(*CGlobals::Bnum[0 as ::core::ffi::c_int as usize]
                                                                                        .offset(n2 as isize))
                                                                                        .offset(mm as isize))
                                                                                        .offset(i as isize) as ::core::ffi::c_double;
                                                                                        'port_c_scope_26165: {
                                                                                            k = 0 as ::core::ffi::c_int;
                                                                                            while k
                                                                                        < *(*(*CGlobals::Bnum[1 as ::core::ffi::c_int as usize]
                                                                                            .offset(n2 as isize))
                                                                                            .offset(mm as isize))
                                                                                            .offset(i as isize)
                                                                                    {
                                                                                        'port_c_scope_26372: {
                                                                                            k1 = *(*CGlobals::SindB.offset(n2 as isize))
                                                                                                .offset(
                                                                                                    (2 as ::core::ffi::c_int * mm + 1 as ::core::ffi::c_int)
                                                                                                        as isize,
                                                                                                )
                                                                                                + *(*(*(*CGlobals::Bi[1 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n2 as isize))
                                                                                                    .offset(mm as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(k as isize);
                                                                                            csum1 = Port_cadd(
                                                                                                csum1,
                                                                                                Port_cmul(
                                                                                                    *(*(*(*CGlobals::Bx[1 as ::core::ffi::c_int as usize]
                                                                                                        .offset(n2 as isize))
                                                                                                        .offset(mm as isize))
                                                                                                        .offset(i as isize))
                                                                                                        .offset(k as isize),
                                                                                                    *(*CGlobals::Vvec.offset(j as isize)).offset(k1 as isize),
                                                                                                ),
                                                                                            );
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                        }
                                                                                        numop0
                                                                                    += *(*(*CGlobals::Bnum[1 as ::core::ffi::c_int as usize]
                                                                                        .offset(n2 as isize))
                                                                                        .offset(mm as isize))
                                                                                        .offset(i as isize) as ::core::ffi::c_double;
                                                                                        m5 = 1 as ::core::ffi::c_int;
                                                                                        'port_c_scope_26168: {
                                                                                            l = 0 as ::core::ffi::c_int;
                                                                                            while l < n1
                                                                                        - n2
                                                                                    {
                                                                                        m5 *= 2 as ::core::ffi::c_int;
                                                                                        l += 1;
                                                                                    }
                                                                                        }
                                                                                        m3 =
                                                                                            mm / m5;
                                                                                        m4 = mm / (m5 / 2 as ::core::ffi::c_int)
                                                                                    % 2 as ::core::ffi::c_int;
                                                                                        'port_c_scope_26171: {
                                                                                            k = 0 as ::core::ffi::c_int;
                                                                                            while k
                                                                                        < *(*(*CGlobals::Bnum[m4 as usize].offset(n1 as isize))
                                                                                            .offset(m3 as isize))
                                                                                            .offset(j as isize)
                                                                                    {
                                                                                        'port_c_scope_26188: {
                                                                                            k1 = *(*(*(*CGlobals::Bi[m4 as usize].offset(n1 as isize))
                                                                                                .offset(m3 as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(k as isize)
                                                                                                + *(*CGlobals::SindB.offset(n1 as isize))
                                                                                                    .offset((2 as ::core::ffi::c_int * m3 + m4) as isize)
                                                                                                - *(*CGlobals::SindC.offset(n2 as isize)).offset(mm as isize);
                                                                                            if k1 == i {
                                                                                                csum1 = Port_csub(
                                                                                                    csum1,
                                                                                                    *(*(*(*CGlobals::Bx[m4 as usize].offset(n1 as isize))
                                                                                                        .offset(m3 as isize))
                                                                                                        .offset(j as isize))
                                                                                                        .offset(k as isize),
                                                                                                );
                                                                                            }
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                        }
                                                                                        *(*CGlobals::Q0.offset(j as isize)).offset(i as isize) = csum1;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_26035: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < nsr {
                                                                                    'port_c_scope_26039: {
                                                                                        csum1 = Port_c(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                        'port_c_scope_26041: {
                                                                                            k = 0 as ::core::ffi::c_int;
                                                                                            while k < nsr {
                                                                                        'port_c_scope_26059: {
                                                                                            csum1 = Port_cadd(
                                                                                                csum1,
                                                                                                Port_cmul(
                                                                                                    Port_rcadd(
                                                                                                        (*(*(*CGlobals::IS.offset(n2 as isize)).offset(mm as isize))
                                                                                                            .offset((i * nsr + k) as isize))
                                                                                                            .r,
                                                                                                        Port_crmul(
                                                                                                            Port_c(0.0f64, 1.0f64),
                                                                                                            (*(*(*CGlobals::IS.offset(n2 as isize)).offset(mm as isize))
                                                                                                                .offset((i * nsr + k) as isize))
                                                                                                                .i,
                                                                                                        ),
                                                                                                    ),
                                                                                                    *(*CGlobals::Q0.offset(j as isize)).offset(k as isize),
                                                                                                ),
                                                                                            );
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                        }
                                                                                        *(*CGlobals::Q1.offset(j as isize)).offset(i as isize) = csum1;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        j += Nthrds;
                                                                    }
                                                                }
                                                                // Original C2034-C2034 race on shared numop1: only these original statements are serialized.
                                                                crate::port_openmp::port_critical(
                                                                    || {
                                                                        (*numop1) += numop0;
                                                                    },
                                                                );
                                                            }
                                                        });
                                                    }
                                                    dtime(&raw mut etime1);
                                                    time32 += etime1 - stime1;
                                                    dtime(&raw mut stime1);
                                                    {
                                                        // Original shared locals written by C2047: same-name raw views of their storage.
                                                        let numop1 = &raw mut numop1;
                                                        crate::port_openmp::parallel(&|| {
                                                            // Original C2047 private bindings; the join precedes the original continuation.
                                                            let mut OMPID: ::core::ffi::c_int = 0;
                                                            let mut Nthrds: ::core::ffi::c_int = 0;
                                                            let mut Nprocs: ::core::ffi::c_int = 0;
                                                            let mut j: ::core::ffi::c_int = 0;
                                                            let mut i: ::core::ffi::c_int = 0;
                                                            let mut i2: ::core::ffi::c_int = 0;
                                                            let mut k: ::core::ffi::c_int = 0;
                                                            let mut i1: ::core::ffi::c_int = 0;
                                                            let mut numop0: ::core::ffi::c_double =
                                                                0.;
                                                            'port_c_scope_25401: {
                                                                let mut csum0: dcomplex =
                                                                    dcomplex { r: 0., i: 0. };
                                                                numop0 = 0.0f64;
                                                                OMPID = omp_get_thread_num();
                                                                Nthrds = omp_get_num_threads();
                                                                Nprocs = omp_get_num_procs();
                                                                'port_c_scope_25421: {
                                                                    j = *is1.offset(myid2 as isize)
                                                                        + OMPID;
                                                                    while j
                                                                        <= *ie1
                                                                            .offset(myid2 as isize)
                                                                    {
                                                                        'port_c_scope_25430: {
                                                                            'port_c_scope_25431: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < *(*CGlobals::EindB
                                                                            .offset(n2 as isize))
                                                                        .offset(
                                                                            (2 as ::core::ffi::c_int
                                                                                * mm)
                                                                                as isize,
                                                                        ) - *(*CGlobals::SindB
                                                                            .offset(n2 as isize))
                                                                        .offset(
                                                                            (2 as ::core::ffi::c_int
                                                                                * mm)
                                                                                as isize,
                                                                        ) + 1
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_25771: {
                                                                                i2 = i * nsr;
                                                                                csum0 = Port_c(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                'port_c_scope_25774: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < nsr {
                                                                                        'port_c_scope_25830: {
                                                                                            csum0 = Port_cadd(
                                                                                                csum0,
                                                                                                Port_cmul(
                                                                                                    Port_rcadd(
                                                                                                        (*(*(*CGlobals::Lvec[0 as ::core::ffi::c_int as usize]
                                                                                                            .offset(n2 as isize))
                                                                                                            .offset(mm as isize))
                                                                                                            .offset((i2 + k) as isize))
                                                                                                            .r,
                                                                                                        Port_crmul(
                                                                                                            Port_c(0.0f64, 1.0f64),
                                                                                                            (*(*(*CGlobals::Lvec[0 as ::core::ffi::c_int as usize]
                                                                                                                .offset(n2 as isize))
                                                                                                                .offset(mm as isize))
                                                                                                                .offset((i2 + k) as isize))
                                                                                                                .i,
                                                                                                        ),
                                                                                                    ),
                                                                                                    *(*CGlobals::Q1.offset(j as isize)).offset(k as isize),
                                                                                                ),
                                                                                            );
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*CGlobals::Vvec.offset(j as isize))
                                                                                    .offset(
                                                                                        (*(*CGlobals::SindB.offset(n2 as isize))
                                                                                            .offset((2 as ::core::ffi::c_int * mm) as isize) + i)
                                                                                            as isize,
                                                                                    ) = Port_cadd(
                                                                                    *(*CGlobals::Vvec.offset(j as isize))
                                                                                        .offset(
                                                                                            (*(*CGlobals::SindB.offset(n2 as isize))
                                                                                                .offset((2 as ::core::ffi::c_int * mm) as isize) + i)
                                                                                                as isize,
                                                                                        ),
                                                                                    csum0,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                            }
                                                                            numop0
                                                                        += (*(*CGlobals::EindB.offset(n2 as isize))
                                                                            .offset((2 as ::core::ffi::c_int * mm) as isize)
                                                                            - *(*CGlobals::SindB.offset(n2 as isize))
                                                                                .offset((2 as ::core::ffi::c_int * mm) as isize)
                                                                            + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                            * nsr as ::core::ffi::c_double;
                                                                            'port_c_scope_25433: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i
                                                                            < *(*CGlobals::EindB.offset(n2 as isize))
                                                                                .offset(
                                                                                    (2 as ::core::ffi::c_int * mm + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                )
                                                                                - *(*CGlobals::SindB.offset(n2 as isize))
                                                                                    .offset(
                                                                                        (2 as ::core::ffi::c_int * mm + 1 as ::core::ffi::c_int)
                                                                                            as isize,
                                                                                    ) + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_25533: {
                                                                                i2 = i * nsr;
                                                                                csum0 = Port_c(0.0f64, 0.0f64);
                                                                                'port_c_scope_25536: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < nsr {
                                                                                        'port_c_scope_25597: {
                                                                                            csum0 = Port_cadd(
                                                                                                csum0,
                                                                                                Port_cmul(
                                                                                                    Port_rcadd(
                                                                                                        (*(*(*CGlobals::Lvec[1 as ::core::ffi::c_int as usize]
                                                                                                            .offset(n2 as isize))
                                                                                                            .offset(mm as isize))
                                                                                                            .offset((i2 + k) as isize))
                                                                                                            .r,
                                                                                                        Port_crmul(
                                                                                                            Port_c(0.0f64, 1.0f64),
                                                                                                            (*(*(*CGlobals::Lvec[1 as ::core::ffi::c_int as usize]
                                                                                                                .offset(n2 as isize))
                                                                                                                .offset(mm as isize))
                                                                                                                .offset((i2 + k) as isize))
                                                                                                                .i,
                                                                                                        ),
                                                                                                    ),
                                                                                                    *(*CGlobals::Q1.offset(j as isize)).offset(k as isize),
                                                                                                ),
                                                                                            );
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*CGlobals::Vvec.offset(j as isize))
                                                                                    .offset(
                                                                                        (*(*CGlobals::SindB.offset(n2 as isize))
                                                                                            .offset(
                                                                                                (2 as ::core::ffi::c_int * mm + 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ) + i) as isize,
                                                                                    ) = Port_cadd(
                                                                                    *(*CGlobals::Vvec.offset(j as isize))
                                                                                        .offset(
                                                                                            (*(*CGlobals::SindB.offset(n2 as isize))
                                                                                                .offset(
                                                                                                    (2 as ::core::ffi::c_int * mm + 1 as ::core::ffi::c_int)
                                                                                                        as isize,
                                                                                                ) + i) as isize,
                                                                                        ),
                                                                                    csum0,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                            }
                                                                            numop0
                                                                        += (*(*CGlobals::EindB.offset(n2 as isize))
                                                                            .offset(
                                                                                (2 as ::core::ffi::c_int * mm + 1 as ::core::ffi::c_int)
                                                                                    as isize,
                                                                            )
                                                                            - *(*CGlobals::SindB.offset(n2 as isize))
                                                                                .offset(
                                                                                    (2 as ::core::ffi::c_int * mm + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                            * nsr as ::core::ffi::c_double;
                                                                            'port_c_scope_25435: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < nsr {
                                                                                    'port_c_scope_25439: {
                                                                                        i1 = *(*CGlobals::SindC
                                                                                    .offset(
                                                                                        n2 as isize,
                                                                                    ))
                                                                                .offset(mm as isize)
                                                                                    + i;
                                                                                        *(*CGlobals::Vvec.offset(j as isize)).offset(i1 as isize) = Port_cneg(
                                                                                    *(*CGlobals::Q1.offset(j as isize)).offset(i as isize),
                                                                                );
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        j += Nthrds;
                                                                    }
                                                                }
                                                                // Original C2105-C2105 race on shared numop1: only these original statements are serialized.
                                                                crate::port_openmp::port_critical(
                                                                    || {
                                                                        (*numop1) += numop0;
                                                                    },
                                                                );
                                                            }
                                                        });
                                                    }
                                                    dtime(&raw mut etime1);
                                                    time33 += etime1 - stime1;
                                                }
                                                m1 += 1;
                                            }
                                        }
                                        mp0 /= 2 as ::core::ffi::c_int;
                                    }
                                    n2 += 1;
                                }
                            }
                            dtime(&raw mut etime2);
                            time34 += etime2 - stime2;
                            dtime(&raw mut etime);
                            time3 += etime - stime;
                            dtime(&raw mut stime);
                            'port_c_scope_20583: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nsc {
                                    'port_c_scope_25290: {
                                        'port_c_scope_25291: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < nsc {
                                                'port_c_scope_25295: {
                                                    *CGlobals::ISTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * nsc
                                                            + 2 as ::core::ffi::c_int * i)
                                                            as isize,
                                                    ) = 0.0f64;
                                                    *CGlobals::ISTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * nsc
                                                            + 2 as ::core::ffi::c_int * i
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = 0.0f64;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_20584: {
                                i = 0 as ::core::ffi::c_int;
                                while i < nsc {
                                    'port_c_scope_25135: {
                                        'port_c_scope_25136: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *(*(*CGlobals::Cnum.offset(n1 as isize))
                                                .offset(m as isize))
                                            .offset(i as isize)
                                            {
                                                'port_c_scope_25140: {
                                                    j1 = *(*(*(*CGlobals::Ci.offset(n1 as isize))
                                                        .offset(m as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    if *is1.offset(myid2 as isize) <= j1
                                                        && j1 <= *ie1.offset(myid2 as isize)
                                                    {
                                                        'port_c_scope_25144: {
                                                            *CGlobals::ISTmp.offset(
                                                                (2 as ::core::ffi::c_int * j1 * nsc
                                                                    + 2 as ::core::ffi::c_int * i)
                                                                    as isize,
                                                            ) = (*(*(*(*CGlobals::Cx
                                                                .offset(n1 as isize))
                                                            .offset(m as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .r;
                                                            *CGlobals::ISTmp.offset(
                                                                (2 as ::core::ffi::c_int * j1 * nsc
                                                                    + 2 as ::core::ffi::c_int * i
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = (*(*(*(*CGlobals::Cx
                                                                .offset(n1 as isize))
                                                            .offset(m as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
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
                            dtime(&raw mut stime1);
                            crate::port_openmp::parallel(&|| {
                                // Original C2161 private bindings; the join precedes the original continuation.
                                let mut OMPID: ::core::ffi::c_int = 0;
                                let mut Nthrds: ::core::ffi::c_int = 0;
                                let mut Nprocs: ::core::ffi::c_int = 0;
                                let mut j: ::core::ffi::c_int = 0;
                                let mut i: ::core::ffi::c_int = 0;
                                let mut k: ::core::ffi::c_int = 0;
                                let mut k1: ::core::ffi::c_int = 0;
                                'port_c_scope_20586: {
                                    let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
                                    OMPID = omp_get_thread_num();
                                    Nthrds = omp_get_num_threads();
                                    Nprocs = omp_get_num_procs();
                                    'port_c_scope_24803: {
                                        j = *is1.offset(myid2 as isize) + OMPID;
                                        while j <= *ie1.offset(myid2 as isize) {
                                            'port_c_scope_24807: {
                                                'port_c_scope_24808: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < nsc {
                                                        'port_c_scope_24812: {
                                                            csum1 = Port_c(0.0f64, 0.0f64);
                                                            'port_c_scope_24814: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < *(*(*CGlobals::Bnum[0
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    .offset(n1 as isize))
                                                                .offset(m as isize))
                                                                .offset(i as isize)
                                                                {
                                                                    'port_c_scope_24972: {
                                                                        k1 = *(*CGlobals::SindB
                                                                        .offset(n1 as isize))
                                                                    .offset(
                                                                        (2 as ::core::ffi::c_int
                                                                            * m)
                                                                            as isize,
                                                                    ) + *(*(*(*CGlobals::Bi[0
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        .offset(n1 as isize))
                                                                    .offset(m as isize))
                                                                    .offset(i as isize))
                                                                    .offset(k as isize);
                                                                        csum1 = Port_cadd(
                                                                        csum1,
                                                                        Port_cmul(
                                                                            *(*(*(*CGlobals::Bx[0 as ::core::ffi::c_int as usize]
                                                                                .offset(n1 as isize))
                                                                                .offset(m as isize))
                                                                                .offset(i as isize))
                                                                                .offset(k as isize),
                                                                            *(*CGlobals::Vvec.offset(j as isize)).offset(k1 as isize),
                                                                        ),
                                                                    );
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            'port_c_scope_24815: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < *(*(*CGlobals::Bnum[1
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    .offset(n1 as isize))
                                                                .offset(m as isize))
                                                                .offset(i as isize)
                                                                {
                                                                    'port_c_scope_24864: {
                                                                        k1 = *(*CGlobals::SindB.offset(n1 as isize))
                                                                        .offset(
                                                                            (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int)
                                                                                as isize,
                                                                        )
                                                                        + *(*(*(*CGlobals::Bi[1 as ::core::ffi::c_int as usize]
                                                                            .offset(n1 as isize))
                                                                            .offset(m as isize))
                                                                            .offset(i as isize))
                                                                            .offset(k as isize);
                                                                        csum1 = Port_cadd(
                                                                        csum1,
                                                                        Port_cmul(
                                                                            *(*(*(*CGlobals::Bx[1 as ::core::ffi::c_int as usize]
                                                                                .offset(n1 as isize))
                                                                                .offset(m as isize))
                                                                                .offset(i as isize))
                                                                                .offset(k as isize),
                                                                            *(*CGlobals::Vvec.offset(j as isize)).offset(k1 as isize),
                                                                        ),
                                                                    );
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            *CGlobals::ISTmp.offset(
                                                                (2 as ::core::ffi::c_int * j * nsc
                                                                    + 2 as ::core::ffi::c_int * i)
                                                                    as isize,
                                                            ) -= csum1.r;
                                                            *CGlobals::ISTmp.offset(
                                                                (2 as ::core::ffi::c_int * j * nsc
                                                                    + 2 as ::core::ffi::c_int * i
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) -= csum1.i;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            j += Nthrds;
                                        }
                                    }
                                }
                            });
                            if (1 as ::core::ffi::c_int) < numprocs2 {
                                'port_c_scope_24573: {
                                    size0 = (*ie1.offset(myid2 as isize)
                                        - *is1.offset(myid2 as isize)
                                        + 1 as ::core::ffi::c_int)
                                        * nsc
                                        * 2 as ::core::ffi::c_int;
                                    if size0 < 0 as ::core::ffi::c_int {
                                        size0 = 0 as ::core::ffi::c_int;
                                    }
                                    k0 =
                                        2 as ::core::ffi::c_int * *is1.offset(myid2 as isize) * nsc;
                                    if k0 < 0 as ::core::ffi::c_int {
                                        k0 = 0 as ::core::ffi::c_int;
                                    }
                                    'port_c_scope_24578: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs2 {
                                            'port_c_scope_24703: {
                                                MPI_Isend(
                                                    CGlobals::ISTmp.offset(k0 as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *const ::core::ffi::c_void,
                                                    size0,
                                                    MPI_DOUBLE,
                                                    ID,
                                                    tag,
                                                    MPI_Comm,
                                                    request_send.offset(ID as isize)
                                                        as *mut MPI_Request,
                                                );
                                            }
                                            ID += 1;
                                        }
                                    }
                                    'port_c_scope_24579: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs2 {
                                            'port_c_scope_24603: {
                                                size1 = (*ie1.offset(ID as isize)
                                                    - *is1.offset(ID as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * nsc
                                                    * 2 as ::core::ffi::c_int;
                                                if size1 < 0 as ::core::ffi::c_int {
                                                    size1 = 0 as ::core::ffi::c_int;
                                                }
                                                k1 = 2 as ::core::ffi::c_int
                                                    * *is1.offset(ID as isize)
                                                    * nsc;
                                                if k1 < 0 as ::core::ffi::c_int {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                }
                                                MPI_Irecv(
                                                    CGlobals::ISTmp.offset(k1 as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    size1,
                                                    MPI_DOUBLE,
                                                    ID,
                                                    tag,
                                                    MPI_Comm,
                                                    request_recv.offset(ID as isize)
                                                        as *mut MPI_Request,
                                                );
                                            }
                                            ID += 1;
                                        }
                                    }
                                    MPI_Waitall(
                                        numprocs2,
                                        request_recv as *mut MPI_Request,
                                        stat_send,
                                    );
                                    MPI_Waitall(
                                        numprocs2,
                                        request_send as *mut MPI_Request,
                                        stat_send,
                                    );
                                }
                            }
                            'port_c_scope_20588: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nsc {
                                    'port_c_scope_24472: {
                                        'port_c_scope_24473: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < nsc {
                                                'port_c_scope_24477: {
                                                    (*(*(*CGlobals::IS.offset(n1 as isize))
                                                        .offset(m as isize))
                                                    .offset((j * nsc + i) as isize))
                                                    .r = *CGlobals::ISTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * nsc
                                                            + 2 as ::core::ffi::c_int * i)
                                                            as isize,
                                                    );
                                                    (*(*(*CGlobals::IS.offset(n1 as isize))
                                                        .offset(m as isize))
                                                    .offset((j * nsc + i) as isize))
                                                    .i = *CGlobals::ISTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * nsc
                                                            + 2 as ::core::ffi::c_int * i
                                                            + 1 as ::core::ffi::c_int)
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
                            dtime(&raw mut etime1);
                            time41 += etime1 - stime1;
                            'port_c_scope_20591: {
                                j = *is1.offset(myid2 as isize);
                                while j <= *ie1.offset(myid2 as isize) {
                                    'port_c_scope_24366: {
                                        'port_c_scope_24367: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < Nmat {
                                                'port_c_scope_24371: {
                                                    *CGlobals::VvecTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * Nmat
                                                            + 2 as ::core::ffi::c_int * i)
                                                            as isize,
                                                    ) = (*(*CGlobals::Vvec.offset(j as isize))
                                                        .offset(i as isize))
                                                    .r;
                                                    *CGlobals::VvecTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * Nmat
                                                            + 2 as ::core::ffi::c_int * i
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) = (*(*CGlobals::Vvec.offset(j as isize))
                                                        .offset(i as isize))
                                                    .i;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            if (1 as ::core::ffi::c_int) < numprocs2 {
                                'port_c_scope_24149: {
                                    size0 = (*ie1.offset(myid2 as isize)
                                        - *is1.offset(myid2 as isize)
                                        + 1 as ::core::ffi::c_int)
                                        * Nmat
                                        * 2 as ::core::ffi::c_int;
                                    if size0 < 0 as ::core::ffi::c_int {
                                        size0 = 0 as ::core::ffi::c_int;
                                    }
                                    k0 = 2 as ::core::ffi::c_int
                                        * *is1.offset(myid2 as isize)
                                        * Nmat;
                                    if k0 < 0 as ::core::ffi::c_int {
                                        k0 = 0 as ::core::ffi::c_int;
                                    }
                                    'port_c_scope_24154: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs2 {
                                            'port_c_scope_24264: {
                                                MPI_Isend(
                                                    CGlobals::VvecTmp.offset(k0 as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *const ::core::ffi::c_void,
                                                    size0,
                                                    MPI_DOUBLE,
                                                    ID,
                                                    tag,
                                                    MPI_Comm,
                                                    request_send.offset(ID as isize)
                                                        as *mut MPI_Request,
                                                );
                                            }
                                            ID += 1;
                                        }
                                    }
                                    'port_c_scope_24155: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs2 {
                                            'port_c_scope_24159: {
                                                size1 = (*ie1.offset(ID as isize)
                                                    - *is1.offset(ID as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * Nmat
                                                    * 2 as ::core::ffi::c_int;
                                                if size1 < 0 as ::core::ffi::c_int {
                                                    size1 = 0 as ::core::ffi::c_int;
                                                }
                                                k1 = 2 as ::core::ffi::c_int
                                                    * *is1.offset(ID as isize)
                                                    * Nmat;
                                                if k1 < 0 as ::core::ffi::c_int {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                }
                                                MPI_Irecv(
                                                    CGlobals::VvecTmp.offset(k1 as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    size1,
                                                    MPI_DOUBLE,
                                                    ID,
                                                    tag,
                                                    MPI_Comm,
                                                    request_recv.offset(ID as isize)
                                                        as *mut MPI_Request,
                                                );
                                            }
                                            ID += 1;
                                        }
                                    }
                                }
                            }
                            dtime(&raw mut stime1);
                            if (0 as ::core::ffi::c_int) < nsc {
                                Lapack_LU_Zinverse(
                                    nsc,
                                    *(*CGlobals::IS.offset(n1 as isize)).offset(m as isize),
                                );
                            }
                            dtime(&raw mut etime1);
                            time42 += etime1 - stime1;
                            dtime(&raw mut etime);
                            time4 += etime - stime;
                            if (1 as ::core::ffi::c_int) < numprocs2 {
                                'port_c_scope_24068: {
                                    MPI_Waitall(
                                        numprocs2,
                                        request_recv as *mut MPI_Request,
                                        stat_send,
                                    );
                                    MPI_Waitall(
                                        numprocs2,
                                        request_send as *mut MPI_Request,
                                        stat_send,
                                    );
                                }
                            }
                            'port_c_scope_20600: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nsc {
                                    'port_c_scope_23912: {
                                        'port_c_scope_23913: {
                                            i = *(*CGlobals::SindB.offset(n1 as isize))
                                                .offset((2 as ::core::ffi::c_int * m) as isize);
                                            while i
                                                <= *(*CGlobals::EindB.offset(n1 as isize))
                                                    .offset((2 as ::core::ffi::c_int * m) as isize)
                                            {
                                                'port_c_scope_23917: {
                                                    (*(*(*CGlobals::Lvec
                                                        [0 as ::core::ffi::c_int as usize]
                                                        .offset(n1 as isize))
                                                    .offset(m as isize))
                                                    .offset(
                                                        ((i - *(*CGlobals::SindB
                                                            .offset(n1 as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m) as isize,
                                                        )) * nsc
                                                            + j)
                                                            as isize,
                                                    ))
                                                    .r = *CGlobals::VvecTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * Nmat
                                                            + 2 as ::core::ffi::c_int * i)
                                                            as isize,
                                                    );
                                                    (*(*(*CGlobals::Lvec
                                                        [0 as ::core::ffi::c_int as usize]
                                                        .offset(n1 as isize))
                                                    .offset(m as isize))
                                                    .offset(
                                                        ((i - *(*CGlobals::SindB
                                                            .offset(n1 as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m) as isize,
                                                        )) * nsc
                                                            + j)
                                                            as isize,
                                                    ))
                                                    .i = *CGlobals::VvecTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * Nmat
                                                            + 2 as ::core::ffi::c_int * i
                                                            + 1 as ::core::ffi::c_int)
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
                            'port_c_scope_20601: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nsc {
                                    'port_c_scope_23746: {
                                        'port_c_scope_23747: {
                                            i = *(*CGlobals::SindB.offset(n1 as isize)).offset(
                                                (2 as ::core::ffi::c_int * m
                                                    + 1 as ::core::ffi::c_int)
                                                    as isize,
                                            );
                                            while i
                                                <= *(*CGlobals::EindB.offset(n1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * m
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                )
                                            {
                                                'port_c_scope_23751: {
                                                    (*(*(*CGlobals::Lvec
                                                        [1 as ::core::ffi::c_int as usize]
                                                        .offset(n1 as isize))
                                                    .offset(m as isize))
                                                    .offset(
                                                        ((i - *(*CGlobals::SindB
                                                            .offset(n1 as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m
                                                                + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        )) * nsc
                                                            + j)
                                                            as isize,
                                                    ))
                                                    .r = *CGlobals::VvecTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * Nmat
                                                            + 2 as ::core::ffi::c_int * i)
                                                            as isize,
                                                    );
                                                    (*(*(*CGlobals::Lvec
                                                        [1 as ::core::ffi::c_int as usize]
                                                        .offset(n1 as isize))
                                                    .offset(m as isize))
                                                    .offset(
                                                        ((i - *(*CGlobals::SindB
                                                            .offset(n1 as isize))
                                                        .offset(
                                                            (2 as ::core::ffi::c_int * m
                                                                + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        )) * nsc
                                                            + j)
                                                            as isize,
                                                    ))
                                                    .i = *CGlobals::VvecTmp.offset(
                                                        (2 as ::core::ffi::c_int * j * Nmat
                                                            + 2 as ::core::ffi::c_int * i
                                                            + 1 as ::core::ffi::c_int)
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
                            ID = 0 as ::core::ffi::c_int;
                            'port_c_scope_20603: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *(*CGlobals::EindB.offset(n1 as isize)).offset(
                                    (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int)
                                        as isize,
                                ) - *(*CGlobals::SindB.offset(n1 as isize))
                                    .offset((2 as ::core::ffi::c_int * m) as isize)
                                    + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_23664: {
                                        i2 = i + *(*CGlobals::SindB.offset(n1 as isize))
                                            .offset((2 as ::core::ffi::c_int * m) as isize);
                                        *Row2ID.offset(i2 as isize) = ID;
                                        ID += 1;
                                        ID = ID % numprocs2;
                                    }
                                    i += 1;
                                }
                            }
                            dtime(&raw mut stime);
                            if (0 as ::core::ffi::c_int) < nsc {
                                'port_c_scope_20621: {
                                    dtime(&raw mut stime1);
                                    {
                                        // Original shared locals written by C2358: same-name raw views of their storage.
                                        let numop2 = &raw mut numop2;
                                        crate::port_openmp::parallel(&|| {
                                            // Original C2358 private bindings; the join precedes the original continuation.
                                            let mut OMPID: ::core::ffi::c_int = 0;
                                            let mut Nthrds: ::core::ffi::c_int = 0;
                                            let mut Nprocs: ::core::ffi::c_int = 0;
                                            let mut i: ::core::ffi::c_int = 0;
                                            let mut i2: ::core::ffi::c_int = 0;
                                            let mut j: ::core::ffi::c_int = 0;
                                            let mut j2: ::core::ffi::c_int = 0;
                                            let mut k: ::core::ffi::c_int = 0;
                                            let mut i3: ::core::ffi::c_int = 0;
                                            let mut j3: ::core::ffi::c_int = 0;
                                            let mut dcsum0: dcomplex = dcomplex { r: 0., i: 0. };
                                            let mut numop0: ::core::ffi::c_double = 0.;
                                            'port_c_scope_20623: {
                                                numop0 = 0.0f64;
                                                OMPID = omp_get_thread_num();
                                                Nthrds = omp_get_num_threads();
                                                Nprocs = omp_get_num_procs();
                                                'port_c_scope_22953: {
                                                    i = OMPID;
                                                    while i < *(*CGlobals::EindB
                                                        .offset(n1 as isize))
                                                    .offset((2 as ::core::ffi::c_int * m) as isize)
                                                        - *(*CGlobals::SindB.offset(n1 as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m)
                                                                    as isize,
                                                            )
                                                        + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_23303: {
                                                            if *Row2ID.offset(
                                                                (i + *(*CGlobals::SindB
                                                                    .offset(n1 as isize))
                                                                .offset(
                                                                    (2 as ::core::ffi::c_int * m)
                                                                        as isize,
                                                                ))
                                                                    as isize,
                                                            ) == myid2
                                                            {
                                                                'port_c_scope_23306: {
                                                                    i2 = i * nsc;
                                                                    'port_c_scope_23308: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < nsc {
                                                                            'port_c_scope_23322: {
                                                                                j2 = j * nsc;
                                                                                dcsum0.r = 0.0f64;
                                                                                dcsum0.i = 0.0f64;
                                                                                'port_c_scope_23326: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < nsc {
                                                                                        'port_c_scope_23371: {
                                                                                            i3 = i2
                                                                                                + k;
                                                                                            j3 = j2
                                                                                                + k;
                                                                                            dcsum0.r
                                                                                        += (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                            .offset(j3 as isize))
                                                                                            .r
                                                                                            * (*(*(*CGlobals::Lvec[0 as ::core::ffi::c_int as usize]
                                                                                                .offset(n1 as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(i3 as isize))
                                                                                                .r
                                                                                            - (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                                .offset(j3 as isize))
                                                                                                .i
                                                                                                * (*(*(*CGlobals::Lvec[0 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n1 as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(i3 as isize))
                                                                                                    .i;
                                                                                            dcsum0.i
                                                                                        += (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                            .offset(j3 as isize))
                                                                                            .i
                                                                                            * (*(*(*CGlobals::Lvec[0 as ::core::ffi::c_int as usize]
                                                                                                .offset(n1 as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(i3 as isize))
                                                                                                .r
                                                                                            + (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                                .offset(j3 as isize))
                                                                                                .r
                                                                                                * (*(*(*CGlobals::Lvec[0 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n1 as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(i3 as isize))
                                                                                                    .i;
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*CGlobals::Vvec2
                                                                            .offset(
                                                                                (i
                                                                                    + *(*CGlobals::SindB.offset(n1 as isize))
                                                                                        .offset((2 as ::core::ffi::c_int * m) as isize)) as isize,
                                                                            ))
                                                                            .offset(j as isize) = Port_rcadd(
                                                                            dcsum0.r,
                                                                            Port_crmul(Port_c(0.0f64, 1.0f64), dcsum0.i),
                                                                        );
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                    numop0 += nsc as ::core::ffi::c_double
                                                                * nsc as ::core::ffi::c_double;
                                                                }
                                                            }
                                                        }
                                                        i += Nthrds;
                                                    }
                                                }
                                                'port_c_scope_22954: {
                                                    i = OMPID;
                                                    while i < *(*CGlobals::EindB
                                                        .offset(n1 as isize))
                                                    .offset(
                                                        (2 as ::core::ffi::c_int * m
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) - *(*CGlobals::SindB
                                                        .offset(n1 as isize))
                                                    .offset(
                                                        (2 as ::core::ffi::c_int * m
                                                            + 1 as ::core::ffi::c_int)
                                                            as isize,
                                                    ) + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_22964: {
                                                            if *Row2ID.offset(
                                                                (i + *(*CGlobals::SindB
                                                                    .offset(n1 as isize))
                                                                .offset(
                                                                    (2 as ::core::ffi::c_int * m
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                    as isize,
                                                            ) == myid2
                                                            {
                                                                'port_c_scope_22967: {
                                                                    i2 = i * nsc;
                                                                    'port_c_scope_22969: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < nsc {
                                                                            'port_c_scope_22983: {
                                                                                j2 = j * nsc;
                                                                                dcsum0.r = 0.0f64;
                                                                                dcsum0.i = 0.0f64;
                                                                                'port_c_scope_22987: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < nsc {
                                                                                        'port_c_scope_23035: {
                                                                                            j3 = j2
                                                                                                + k;
                                                                                            i3 = i2
                                                                                                + k;
                                                                                            dcsum0.r
                                                                                        += (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                            .offset(j3 as isize))
                                                                                            .r
                                                                                            * (*(*(*CGlobals::Lvec[1 as ::core::ffi::c_int as usize]
                                                                                                .offset(n1 as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(i3 as isize))
                                                                                                .r
                                                                                            - (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                                .offset(j3 as isize))
                                                                                                .i
                                                                                                * (*(*(*CGlobals::Lvec[1 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n1 as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(i3 as isize))
                                                                                                    .i;
                                                                                            dcsum0.i
                                                                                        += (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                            .offset(j3 as isize))
                                                                                            .i
                                                                                            * (*(*(*CGlobals::Lvec[1 as ::core::ffi::c_int as usize]
                                                                                                .offset(n1 as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(i3 as isize))
                                                                                                .r
                                                                                            + (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                                .offset(j3 as isize))
                                                                                                .r
                                                                                                * (*(*(*CGlobals::Lvec[1 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n1 as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(i3 as isize))
                                                                                                    .i;
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*CGlobals::Vvec2
                                                                            .offset(
                                                                                (i
                                                                                    + *(*CGlobals::SindB.offset(n1 as isize))
                                                                                        .offset(
                                                                                            (2 as ::core::ffi::c_int * m + 1 as ::core::ffi::c_int)
                                                                                                as isize,
                                                                                        )) as isize,
                                                                            ))
                                                                            .offset(j as isize) = Port_rcadd(
                                                                            dcsum0.r,
                                                                            Port_crmul(Port_c(0.0f64, 1.0f64), dcsum0.i),
                                                                        );
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                    numop0 += nsc as ::core::ffi::c_double
                                                                * nsc as ::core::ffi::c_double;
                                                                }
                                                            }
                                                        }
                                                        i += Nthrds;
                                                    }
                                                }
                                                // Original C2428-C2428 race on shared numop2: only these original statements are serialized.
                                                crate::port_openmp::port_critical(|| {
                                                    (*numop2) += numop0;
                                                });
                                            }
                                        });
                                    }
                                    dtime(&raw mut etime1);
                                    time51 += etime1 - stime1;
                                    dtime(&raw mut stime1);
                                    n2 = 0 as ::core::ffi::c_int;
                                    'port_c_scope_20628: {
                                        m1 = 0 as ::core::ffi::c_int;
                                        while m1 < m2 {
                                            'port_c_scope_22209: {
                                                m3 = m2 * m + m1;
                                                crate::port_openmp::parallel(&|| {
                                                    // Original C2445 private bindings; the join precedes the original continuation.
                                                    let mut OMPID: ::core::ffi::c_int = 0;
                                                    let mut Nthrds: ::core::ffi::c_int = 0;
                                                    let mut Nprocs: ::core::ffi::c_int = 0;
                                                    let mut k2: ::core::ffi::c_int = 0;
                                                    let mut i: ::core::ffi::c_int = 0;
                                                    let mut i2: ::core::ffi::c_int = 0;
                                                    let mut j: ::core::ffi::c_int = 0;
                                                    let mut j2: ::core::ffi::c_int = 0;
                                                    let mut nsc2: ::core::ffi::c_int = 0;
                                                    let mut k: ::core::ffi::c_int = 0;
                                                    'port_c_scope_22211: {
                                                        let mut csum1: dcomplex =
                                                            dcomplex { r: 0., i: 0. };
                                                        let mut ctmp2: dcomplex =
                                                            dcomplex { r: 0., i: 0. };
                                                        OMPID = omp_get_thread_num();
                                                        Nthrds = omp_get_num_threads();
                                                        Nprocs = omp_get_num_procs();
                                                        if m2 == 1 as ::core::ffi::c_int {
                                                            k2 = 0 as ::core::ffi::c_int;
                                                        } else {
                                                            k2 = (m2 / 2 as ::core::ffi::c_int
                                                                <= m1)
                                                                as ::core::ffi::c_int;
                                                        }
                                                        'port_c_scope_22217: {
                                                            i = *(*CGlobals::SindB
                                                                .offset(n2 as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m3)
                                                                    as isize,
                                                            ) + OMPID;
                                                            while i
                                                                <= *(*CGlobals::EindB
                                                                    .offset(n2 as isize))
                                                                .offset(
                                                                    (2 as ::core::ffi::c_int * m3)
                                                                        as isize,
                                                                )
                                                            {
                                                                'port_c_scope_22570: {
                                                                    if *Row2ID.offset(i as isize)
                                                                        == myid2
                                                                    {
                                                                        'port_c_scope_22573: {
                                                                            i2 = i - *(*CGlobals::SindB
                                                                            .offset(n2 as isize))
                                                                        .offset(
                                                                            (2 as ::core::ffi::c_int
                                                                                * m3)
                                                                                as isize,
                                                                        );
                                                                            'port_c_scope_22575: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j
                                                                                < *(*CGlobals::Anum.offset((2 as ::core::ffi::c_int * m3) as isize))
                                                                                    .offset(i2 as isize)
                                                                            {
                                                                                'port_c_scope_22579: {
                                                                                    j2 = *(*(*CGlobals::Ai
                                                                                        .offset((2 as ::core::ffi::c_int * m3) as isize))
                                                                                        .offset(i2 as isize))
                                                                                        .offset(j as isize)
                                                                                        + *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset((2 as ::core::ffi::c_int * m3) as isize)
                                                                                        - *(*CGlobals::SindB.offset(n1 as isize))
                                                                                            .offset((2 as ::core::ffi::c_int * m + k2) as isize);
                                                                                    csum1 = Port_c(0.0f64, 0.0f64);
                                                                                    nsc2 = *(*CGlobals::EindC.offset(n1 as isize)).offset(m as isize)
                                                                                        - *(*CGlobals::SindC.offset(n1 as isize)).offset(m as isize)
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    'port_c_scope_22583: {
                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                        while k < nsc2 {
                                                                                            'port_c_scope_22625: {
                                                                                                ctmp2 = Port_rcadd(
                                                                                                    (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset((j2 * nsc2 + k) as isize))
                                                                                                        .r,
                                                                                                    Port_crmul(
                                                                                                        Port_c(0.0f64, 1.0f64),
                                                                                                        (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((j2 * nsc2 + k) as isize))
                                                                                                            .i,
                                                                                                    ),
                                                                                                );
                                                                                                csum1 = Port_cadd(
                                                                                                    csum1,
                                                                                                    Port_cmul(
                                                                                                        *(*CGlobals::Vvec2.offset(i as isize)).offset(k as isize),
                                                                                                        ctmp2,
                                                                                                    ),
                                                                                                );
                                                                                            }
                                                                                            k += 1;
                                                                                        }
                                                                                    }
                                                                                    *(*(*CGlobals::IAx.offset((2 as ::core::ffi::c_int * m3) as isize))
                                                                                        .offset(i2 as isize))
                                                                                        .offset(j as isize) = Port_cadd(
                                                                                        *(*(*CGlobals::IAx.offset((2 as ::core::ffi::c_int * m3) as isize))
                                                                                            .offset(i2 as isize))
                                                                                            .offset(j as isize),
                                                                                        csum1,
                                                                                    );
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                i += Nthrds;
                                                            }
                                                        }
                                                        if m2 == 1 as ::core::ffi::c_int {
                                                            k2 = 1 as ::core::ffi::c_int;
                                                        } else {
                                                            k2 = (m2 / 2 as ::core::ffi::c_int
                                                                <= m1)
                                                                as ::core::ffi::c_int;
                                                        }
                                                        'port_c_scope_22219: {
                                                            i = *(*CGlobals::SindB
                                                                .offset(n2 as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m3
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) + OMPID;
                                                            while i
                                                                <= *(*CGlobals::EindB
                                                                    .offset(n2 as isize))
                                                                .offset(
                                                                    (2 as ::core::ffi::c_int * m3
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            {
                                                                'port_c_scope_22223: {
                                                                    if *Row2ID.offset(i as isize)
                                                                        == myid2
                                                                    {
                                                                        'port_c_scope_22226: {
                                                                            i2 = i
                                                                            - *(*CGlobals::SindB.offset(n2 as isize))
                                                                                .offset(
                                                                                    (2 as ::core::ffi::c_int * m3 + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                );
                                                                            'port_c_scope_22228: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j
                                                                                < *(*CGlobals::Anum
                                                                                    .offset(
                                                                                        (2 as ::core::ffi::c_int * m3 + 1 as ::core::ffi::c_int)
                                                                                            as isize,
                                                                                    ))
                                                                                    .offset(i2 as isize)
                                                                            {
                                                                                'port_c_scope_22232: {
                                                                                    j2 = *(*(*CGlobals::Ai
                                                                                        .offset(
                                                                                            (2 as ::core::ffi::c_int * m3 + 1 as ::core::ffi::c_int)
                                                                                                as isize,
                                                                                        ))
                                                                                        .offset(i2 as isize))
                                                                                        .offset(j as isize)
                                                                                        + *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(
                                                                                                (2 as ::core::ffi::c_int * m3 + 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            )
                                                                                        - *(*CGlobals::SindB.offset(n1 as isize))
                                                                                            .offset((2 as ::core::ffi::c_int * m + k2) as isize);
                                                                                    csum1 = Port_c(0.0f64, 0.0f64);
                                                                                    nsc2 = *(*CGlobals::EindC.offset(n1 as isize)).offset(m as isize)
                                                                                        - *(*CGlobals::SindC.offset(n1 as isize)).offset(m as isize)
                                                                                        + 1 as ::core::ffi::c_int;
                                                                                    'port_c_scope_22236: {
                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                        while k < nsc2 {
                                                                                            'port_c_scope_22283: {
                                                                                                ctmp2 = Port_rcadd(
                                                                                                    (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset((j2 * nsc2 + k) as isize))
                                                                                                        .r,
                                                                                                    Port_crmul(
                                                                                                        Port_c(0.0f64, 1.0f64),
                                                                                                        (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((j2 * nsc2 + k) as isize))
                                                                                                            .i,
                                                                                                    ),
                                                                                                );
                                                                                                csum1 = Port_cadd(
                                                                                                    csum1,
                                                                                                    Port_cmul(
                                                                                                        *(*CGlobals::Vvec2.offset(i as isize)).offset(k as isize),
                                                                                                        ctmp2,
                                                                                                    ),
                                                                                                );
                                                                                            }
                                                                                            k += 1;
                                                                                        }
                                                                                    }
                                                                                    *(*(*CGlobals::IAx
                                                                                        .offset(
                                                                                            (2 as ::core::ffi::c_int * m3 + 1 as ::core::ffi::c_int)
                                                                                                as isize,
                                                                                        ))
                                                                                        .offset(i2 as isize))
                                                                                        .offset(j as isize) = Port_cadd(
                                                                                        *(*(*CGlobals::IAx
                                                                                            .offset(
                                                                                                (2 as ::core::ffi::c_int * m3 + 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ))
                                                                                            .offset(i2 as isize))
                                                                                            .offset(j as isize),
                                                                                        csum1,
                                                                                    );
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                i += Nthrds;
                                                            }
                                                        }
                                                    }
                                                });
                                            }
                                            m1 += 1;
                                        }
                                    }
                                    dtime(&raw mut etime1);
                                    time52 += etime1 - stime1;
                                    dtime(&raw mut stime1);
                                    crate::port_openmp::parallel(&|| {
                                        // Original C2523 private bindings; the join precedes the original continuation.
                                        let mut OMPID: ::core::ffi::c_int = 0;
                                        let mut Nthrds: ::core::ffi::c_int = 0;
                                        let mut Nprocs: ::core::ffi::c_int = 0;
                                        let mut i: ::core::ffi::c_int = 0;
                                        let mut j: ::core::ffi::c_int = 0;
                                        let mut j2: ::core::ffi::c_int = 0;
                                        'port_c_scope_20632: {
                                            OMPID = omp_get_thread_num();
                                            Nthrds = omp_get_num_threads();
                                            Nprocs = omp_get_num_procs();
                                            'port_c_scope_21907: {
                                                i = OMPID;
                                                while i < *(*CGlobals::EindC.offset(n1 as isize))
                                                    .offset(m as isize)
                                                    - *(*CGlobals::SindC.offset(n1 as isize))
                                                        .offset(m as isize)
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_21911: {
                                                        'port_c_scope_21912: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *(*(*CGlobals::Bnum
                                                                [0 as ::core::ffi::c_int as usize]
                                                                .offset(n1 as isize))
                                                            .offset(m as isize))
                                                            .offset(i as isize)
                                                            {
                                                                'port_c_scope_22034: {
                                                                    j2 = *(*CGlobals::SindB
                                                                        .offset(n1 as isize))
                                                                    .offset(
                                                                        (2 as ::core::ffi::c_int
                                                                            * m)
                                                                            as isize,
                                                                    ) + *(*(*(*CGlobals::Bi
                                                                        [0 as ::core::ffi::c_int
                                                                            as usize]
                                                                        .offset(n1 as isize))
                                                                    .offset(m as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    if *Row2ID.offset(j2 as isize)
                                                                        == myid2
                                                                    {
                                                                        'port_c_scope_22038: {
                                                                            *(*(*(*CGlobals::IBx[0
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            .offset(
                                                                                n1 as isize,
                                                                            ))
                                                                        .offset(m as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) =
                                                                            Port_cneg(
                                                                                *(*CGlobals::Vvec2.offset(
                                                                                    j2 as isize,
                                                                                ))
                                                                                .offset(i as isize),
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                        'port_c_scope_21913: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *(*(*CGlobals::Bnum
                                                                [1 as ::core::ffi::c_int as usize]
                                                                .offset(n1 as isize))
                                                            .offset(m as isize))
                                                            .offset(i as isize)
                                                            {
                                                                'port_c_scope_21917: {
                                                                    j2 = *(*CGlobals::SindB.offset(n1 as isize))
                                                                    .offset(
                                                                    (2 as ::core::ffi::c_int * m
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) + *(*(*(*CGlobals::Bi[1
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    .offset(n1 as isize))
                                                                .offset(m as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                    if *Row2ID.offset(j2 as isize)
                                                                        == myid2
                                                                    {
                                                                        'port_c_scope_21921: {
                                                                            *(*(*(*CGlobals::IBx[1
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            .offset(
                                                                                n1 as isize,
                                                                            ))
                                                                        .offset(m as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) =
                                                                            Port_cneg(
                                                                                *(*CGlobals::Vvec2.offset(
                                                                                    j2 as isize,
                                                                                ))
                                                                                .offset(i as isize),
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += Nthrds;
                                                }
                                            }
                                        }
                                    });
                                    dtime(&raw mut etime1);
                                    time53 += etime1 - stime1;
                                    dtime(&raw mut stime1);
                                    crate::port_openmp::parallel(&|| {
                                        // Original C2568 private bindings; the join precedes the original continuation.
                                        let mut OMPID: ::core::ffi::c_int = 0;
                                        let mut Nthrds: ::core::ffi::c_int = 0;
                                        let mut Nprocs: ::core::ffi::c_int = 0;
                                        let mut mp0: ::core::ffi::c_int = 0;
                                        let mut n2: ::core::ffi::c_int = 0;
                                        let mut m1: ::core::ffi::c_int = 0;
                                        let mut m3: ::core::ffi::c_int = 0;
                                        let mut k2: ::core::ffi::c_int = 0;
                                        let mut i: ::core::ffi::c_int = 0;
                                        let mut i2: ::core::ffi::c_int = 0;
                                        let mut j: ::core::ffi::c_int = 0;
                                        let mut j2: ::core::ffi::c_int = 0;
                                        let mut nsc2: ::core::ffi::c_int = 0;
                                        let mut k: ::core::ffi::c_int = 0;
                                        'port_c_scope_20636: {
                                            let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
                                            let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
                                            OMPID = omp_get_thread_num();
                                            Nthrds = omp_get_num_threads();
                                            Nprocs = omp_get_num_procs();
                                            mp0 = m2;
                                            'port_c_scope_21223: {
                                                n2 = 0 as ::core::ffi::c_int;
                                                while n2 < n1 {
                                                    'port_c_scope_21227: {
                                                        'port_c_scope_21228: {
                                                            m1 = 0 as ::core::ffi::c_int;
                                                            while m1 < mp0 {
                                                                'port_c_scope_21236: {
                                                                    m3 = mp0 * m + m1;
                                                                    k2 = (mp0
                                                                        / 2 as ::core::ffi::c_int
                                                                        <= m1)
                                                                        as ::core::ffi::c_int;
                                                                    'port_c_scope_21239: {
                                                                        i = *(*CGlobals::SindC
                                                                            .offset(n2 as isize))
                                                                        .offset(m3 as isize)
                                                                            + OMPID;
                                                                        while i
                                                                            <= *(*CGlobals::EindC
                                                                                .offset(
                                                                                    n2 as isize,
                                                                                ))
                                                                            .offset(m3 as isize)
                                                                        {
                                                                            'port_c_scope_21243: {
                                                                                if *Row2ID.offset(
                                                                                    i as isize,
                                                                                ) == myid2
                                                                                {
                                                                                    'port_c_scope_21246: {
                                                                                        i2 = i - *(*CGlobals::SindC.offset(n2 as isize)).offset(m3 as isize);
                                                                                        'port_c_scope_21248: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j
                                                                                            < *(*(*CGlobals::Bnum[0 as ::core::ffi::c_int as usize]
                                                                                                .offset(n2 as isize))
                                                                                                .offset(m3 as isize))
                                                                                                .offset(i2 as isize)
                                                                                        {
                                                                                            'port_c_scope_21519: {
                                                                                                j2 = *(*(*(*CGlobals::Bi[0 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n2 as isize))
                                                                                                    .offset(m3 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j as isize)
                                                                                                    + *(*CGlobals::SindB.offset(n2 as isize))
                                                                                                        .offset((2 as ::core::ffi::c_int * m3) as isize)
                                                                                                    - *(*CGlobals::SindB.offset(n1 as isize))
                                                                                                        .offset((2 as ::core::ffi::c_int * m + k2) as isize);
                                                                                                csum1 = Port_c(0.0f64, 0.0f64);
                                                                                                nsc2 = *(*CGlobals::EindC.offset(n1 as isize)).offset(m as isize)
                                                                                                    - *(*CGlobals::SindC.offset(n1 as isize)).offset(m as isize)
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                'port_c_scope_21523: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < nsc2 {
                                                                                                        'port_c_scope_21575: {
                                                                                                            ctmp1 = Port_rcadd(
                                                                                                                (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset((j2 * nsc2 + k) as isize))
                                                                                                                    .r,
                                                                                                                Port_crmul(
                                                                                                                    Port_c(0.0f64, 1.0f64),
                                                                                                                    (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                                        .offset(m as isize))
                                                                                                                        .offset((j2 * nsc2 + k) as isize))
                                                                                                                        .i,
                                                                                                                ),
                                                                                                            );
                                                                                                            csum1 = Port_cadd(
                                                                                                                csum1,
                                                                                                                Port_cmul(
                                                                                                                    *(*CGlobals::Vvec2.offset(i as isize)).offset(k as isize),
                                                                                                                    ctmp1,
                                                                                                                ),
                                                                                                            );
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                *(*(*(*CGlobals::IBx[0 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n2 as isize))
                                                                                                    .offset(m3 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j as isize) = Port_cadd(
                                                                                                    *(*(*(*CGlobals::IBx[0 as ::core::ffi::c_int as usize]
                                                                                                        .offset(n2 as isize))
                                                                                                        .offset(m3 as isize))
                                                                                                        .offset(i2 as isize))
                                                                                                        .offset(j as isize),
                                                                                                    csum1,
                                                                                                );
                                                                                            }
                                                                                            j += 1;
                                                                                        }
                                                                                        }
                                                                                        'port_c_scope_21249: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j
                                                                                            < *(*(*CGlobals::Bnum[1 as ::core::ffi::c_int as usize]
                                                                                                .offset(n2 as isize))
                                                                                                .offset(m3 as isize))
                                                                                                .offset(i2 as isize)
                                                                                        {
                                                                                            'port_c_scope_21253: {
                                                                                                j2 = *(*(*(*CGlobals::Bi[1 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n2 as isize))
                                                                                                    .offset(m3 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j as isize)
                                                                                                    + *(*CGlobals::SindB.offset(n2 as isize))
                                                                                                        .offset(
                                                                                                            (2 as ::core::ffi::c_int * m3 + 1 as ::core::ffi::c_int)
                                                                                                                as isize,
                                                                                                        )
                                                                                                    - *(*CGlobals::SindB.offset(n1 as isize))
                                                                                                        .offset((2 as ::core::ffi::c_int * m + k2) as isize);
                                                                                                csum1 = Port_c(0.0f64, 0.0f64);
                                                                                                nsc2 = *(*CGlobals::EindC.offset(n1 as isize)).offset(m as isize)
                                                                                                    - *(*CGlobals::SindC.offset(n1 as isize)).offset(m as isize)
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                'port_c_scope_21257: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < nsc2 {
                                                                                                        'port_c_scope_21310: {
                                                                                                            ctmp1 = Port_rcadd(
                                                                                                                (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset((j2 * nsc2 + k) as isize))
                                                                                                                    .r,
                                                                                                                Port_crmul(
                                                                                                                    Port_c(0.0f64, 1.0f64),
                                                                                                                    (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                                        .offset(m as isize))
                                                                                                                        .offset((j2 * nsc2 + k) as isize))
                                                                                                                        .i,
                                                                                                                ),
                                                                                                            );
                                                                                                            csum1 = Port_cadd(
                                                                                                                csum1,
                                                                                                                Port_cmul(
                                                                                                                    *(*CGlobals::Vvec2.offset(i as isize)).offset(k as isize),
                                                                                                                    ctmp1,
                                                                                                                ),
                                                                                                            );
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                *(*(*(*CGlobals::IBx[1 as ::core::ffi::c_int as usize]
                                                                                                    .offset(n2 as isize))
                                                                                                    .offset(m3 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j as isize) = Port_cadd(
                                                                                                    *(*(*(*CGlobals::IBx[1 as ::core::ffi::c_int as usize]
                                                                                                        .offset(n2 as isize))
                                                                                                        .offset(m3 as isize))
                                                                                                        .offset(i2 as isize))
                                                                                                        .offset(j as isize),
                                                                                                    csum1,
                                                                                                );
                                                                                            }
                                                                                            j += 1;
                                                                                        }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            i += Nthrds;
                                                                        }
                                                                    }
                                                                }
                                                                m1 += 1;
                                                            }
                                                        }
                                                        mp0 /= 2 as ::core::ffi::c_int;
                                                    }
                                                    n2 += 1;
                                                }
                                            }
                                        }
                                    });
                                    dtime(&raw mut etime1);
                                    time54 += etime1 - stime1;
                                    dtime(&raw mut stime1);
                                    crate::port_openmp::parallel(&|| {
                                        // Original C2647 private bindings; the join precedes the original continuation.
                                        let mut OMPID: ::core::ffi::c_int = 0;
                                        let mut Nthrds: ::core::ffi::c_int = 0;
                                        let mut Nprocs: ::core::ffi::c_int = 0;
                                        let mut mp0: ::core::ffi::c_int = 0;
                                        let mut n2: ::core::ffi::c_int = 0;
                                        let mut m1: ::core::ffi::c_int = 0;
                                        let mut m3: ::core::ffi::c_int = 0;
                                        let mut k2: ::core::ffi::c_int = 0;
                                        let mut i: ::core::ffi::c_int = 0;
                                        let mut i2: ::core::ffi::c_int = 0;
                                        let mut j: ::core::ffi::c_int = 0;
                                        let mut j2: ::core::ffi::c_int = 0;
                                        let mut nsc2: ::core::ffi::c_int = 0;
                                        let mut k: ::core::ffi::c_int = 0;
                                        'port_c_scope_20640: {
                                            let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
                                            let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
                                            OMPID = omp_get_thread_num();
                                            Nthrds = omp_get_num_threads();
                                            Nprocs = omp_get_num_procs();
                                            mp0 = m2;
                                            'port_c_scope_20801: {
                                                n2 = 0 as ::core::ffi::c_int;
                                                while n2 < n1 {
                                                    'port_c_scope_20805: {
                                                        'port_c_scope_20806: {
                                                            m1 = 0 as ::core::ffi::c_int;
                                                            while m1 < mp0 {
                                                                'port_c_scope_20815: {
                                                                    m3 = mp0 * m + m1;
                                                                    k2 = (mp0
                                                                        / 2 as ::core::ffi::c_int
                                                                        <= m1)
                                                                        as ::core::ffi::c_int;
                                                                    'port_c_scope_20818: {
                                                                        i = *(*CGlobals::SindC
                                                                            .offset(n2 as isize))
                                                                        .offset(m3 as isize)
                                                                            + OMPID;
                                                                        while i
                                                                            <= *(*CGlobals::EindC
                                                                                .offset(
                                                                                    n2 as isize,
                                                                                ))
                                                                            .offset(m3 as isize)
                                                                        {
                                                                            'port_c_scope_20822: {
                                                                                if *Row2ID.offset(
                                                                                    i as isize,
                                                                                ) == myid2
                                                                                {
                                                                                    'port_c_scope_20825: {
                                                                                        i2 = i - *(*CGlobals::SindC.offset(n2 as isize)).offset(m3 as isize);
                                                                                        'port_c_scope_20827: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j
                                                                                            < *(*(*CGlobals::Cnum.offset(n2 as isize)).offset(m3 as isize))
                                                                                                .offset(i2 as isize)
                                                                                        {
                                                                                            'port_c_scope_20831: {
                                                                                                j2 = *(*(*(*CGlobals::Ci.offset(n2 as isize)).offset(m3 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j as isize)
                                                                                                    + *(*CGlobals::SindC.offset(n2 as isize)).offset(m3 as isize)
                                                                                                    - *(*CGlobals::SindB.offset(n1 as isize))
                                                                                                        .offset((2 as ::core::ffi::c_int * m + k2) as isize);
                                                                                                csum1 = Port_c(0.0f64, 0.0f64);
                                                                                                nsc2 = *(*CGlobals::EindC.offset(n1 as isize)).offset(m as isize)
                                                                                                    - *(*CGlobals::SindC.offset(n1 as isize)).offset(m as isize)
                                                                                                    + 1 as ::core::ffi::c_int;
                                                                                                'port_c_scope_20835: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < nsc2 {
                                                                                                        'port_c_scope_20887: {
                                                                                                            ctmp1 = Port_rcadd(
                                                                                                                (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset((j2 * nsc2 + k) as isize))
                                                                                                                    .r,
                                                                                                                Port_crmul(
                                                                                                                    Port_c(0.0f64, 1.0f64),
                                                                                                                    (*(*(*CGlobals::Lvec[k2 as usize].offset(n1 as isize))
                                                                                                                        .offset(m as isize))
                                                                                                                        .offset((j2 * nsc2 + k) as isize))
                                                                                                                        .i,
                                                                                                                ),
                                                                                                            );
                                                                                                            csum1 = Port_cadd(
                                                                                                                csum1,
                                                                                                                Port_cmul(
                                                                                                                    *(*CGlobals::Vvec2.offset(i as isize)).offset(k as isize),
                                                                                                                    ctmp1,
                                                                                                                ),
                                                                                                            );
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                *(*(*(*CGlobals::ICx.offset(n2 as isize)).offset(m3 as isize))
                                                                                                    .offset(i2 as isize))
                                                                                                    .offset(j as isize) = Port_cadd(
                                                                                                    *(*(*(*CGlobals::ICx.offset(n2 as isize)).offset(m3 as isize))
                                                                                                        .offset(i2 as isize))
                                                                                                        .offset(j as isize),
                                                                                                    csum1,
                                                                                                );
                                                                                            }
                                                                                            j += 1;
                                                                                        }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            i += Nthrds;
                                                                        }
                                                                    }
                                                                }
                                                                m1 += 1;
                                                            }
                                                        }
                                                        mp0 /= 2 as ::core::ffi::c_int;
                                                    }
                                                    n2 += 1;
                                                }
                                            }
                                        }
                                    });
                                    dtime(&raw mut etime1);
                                    time55 += etime1 - stime1;
                                    if myid2 == 0 as ::core::ffi::c_int {
                                        'port_c_scope_20645: {
                                            'port_c_scope_20646: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < nsc {
                                                    'port_c_scope_20650: {
                                                        'port_c_scope_20651: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *(*(*CGlobals::Cnum
                                                                .offset(n1 as isize))
                                                            .offset(m as isize))
                                                            .offset(i as isize)
                                                            {
                                                                'port_c_scope_20655: {
                                                                    j2 = *(*(*(*CGlobals::Ci
                                                                        .offset(n1 as isize))
                                                                    .offset(m as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    *(*(*(*CGlobals::ICx.offset(n1 as isize)).offset(m as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = Port_rcadd(
                                                                        (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                            .offset((j2 * nsc + i) as isize))
                                                                            .r,
                                                                        Port_crmul(
                                                                            Port_c(0.0f64, 1.0f64),
                                                                            (*(*(*CGlobals::IS.offset(n1 as isize)).offset(m as isize))
                                                                                .offset((j2 * nsc + i) as isize))
                                                                                .i,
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
                                        }
                                    }
                                }
                            }
                            dtime(&raw mut etime);
                            time5 += etime - stime;
                        }
                        m += 1;
                    }
                }
                m2 *= 2 as ::core::ffi::c_int;
                mp /= 2 as ::core::ffi::c_int;
            }
            n1 += 1;
        }
    }
    dtime(&raw mut stime);
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17204: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_20242: {
                'port_c_scope_20243: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_20251: {
                            'port_c_scope_20252: {
                                i = *(*CGlobals::SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                {
                                    'port_c_scope_20256: {
                                        'port_c_scope_20257: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *(*(*CGlobals::Bnum
                                                [0 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            ) {
                                                'port_c_scope_20261: {
                                                    j1 = *(*(*(*CGlobals::Bi
                                                        [0 as ::core::ffi::c_int as usize]
                                                        .offset(n as isize))
                                                    .offset(m as isize))
                                                    .offset(
                                                        (i - *(*CGlobals::SindC.offset(n as isize))
                                                            .offset(m as isize))
                                                            as isize,
                                                    ))
                                                    .offset(j as isize);
                                                    j2 = j1
                                                        + *(*CGlobals::SindB.offset(n as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m)
                                                                    as isize,
                                                            );
                                                    i2 = i - *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize);
                                                    i3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                                        .offset(i as isize);
                                                    j3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                                        .offset(j2 as isize);
                                                    k = *(*conv_ind2.offset(i3 as isize))
                                                        .offset(j3 as isize);
                                                    *Tx.offset(k as isize) = Port_c(
                                                        Port_cmul(
                                                            weight,
                                                            *(*(*(*CGlobals::IBx[0
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(j as isize),
                                                        )
                                                        .r,
                                                        0.0f64,
                                                    );
                                                    k = *(*conv_ind2.offset(j3 as isize))
                                                        .offset(i3 as isize);
                                                    *Tx.offset(k as isize) = Port_c(
                                                        Port_cmul(
                                                            weight,
                                                            *(*(*(*CGlobals::IBx[0
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(j as isize),
                                                        )
                                                        .r,
                                                        0.0f64,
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
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17206: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_19937: {
                'port_c_scope_19938: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_19946: {
                            'port_c_scope_19947: {
                                i = *(*CGlobals::SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                {
                                    'port_c_scope_19951: {
                                        'port_c_scope_19952: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *(*(*CGlobals::Bnum
                                                [1 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            ) {
                                                'port_c_scope_19956: {
                                                    j1 = *(*(*(*CGlobals::Bi
                                                        [1 as ::core::ffi::c_int as usize]
                                                        .offset(n as isize))
                                                    .offset(m as isize))
                                                    .offset(
                                                        (i - *(*CGlobals::SindC.offset(n as isize))
                                                            .offset(m as isize))
                                                            as isize,
                                                    ))
                                                    .offset(j as isize);
                                                    j2 = j1
                                                        + *(*CGlobals::SindB.offset(n as isize))
                                                            .offset(
                                                                (2 as ::core::ffi::c_int * m
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                    i2 = i - *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize);
                                                    i3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                                        .offset(i as isize);
                                                    j3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                                        .offset(j2 as isize);
                                                    k = *(*conv_ind2.offset(i3 as isize))
                                                        .offset(j3 as isize);
                                                    *Tx.offset(k as isize) = Port_c(
                                                        Port_cmul(
                                                            weight,
                                                            *(*(*(*CGlobals::IBx[1
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(j as isize),
                                                        )
                                                        .r,
                                                        0.0f64,
                                                    );
                                                    k = *(*conv_ind2.offset(j3 as isize))
                                                        .offset(i3 as isize);
                                                    *Tx.offset(k as isize) = Port_c(
                                                        Port_cmul(
                                                            weight,
                                                            *(*(*(*CGlobals::IBx[1
                                                                as ::core::ffi::c_int
                                                                as usize]
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(j as isize),
                                                        )
                                                        .r,
                                                        0.0f64,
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
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17208: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_19697: {
                'port_c_scope_19698: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_19706: {
                            'port_c_scope_19707: {
                                i = *(*CGlobals::SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                {
                                    'port_c_scope_19711: {
                                        'port_c_scope_19712: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *(*(*CGlobals::Cnum.offset(n as isize))
                                                .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            ) {
                                                'port_c_scope_19716: {
                                                    j1 = *(*(*(*CGlobals::Ci.offset(n as isize))
                                                        .offset(m as isize))
                                                    .offset(
                                                        (i - *(*CGlobals::SindC.offset(n as isize))
                                                            .offset(m as isize))
                                                            as isize,
                                                    ))
                                                    .offset(j as isize);
                                                    j2 = j1
                                                        + *(*CGlobals::SindC.offset(n as isize))
                                                            .offset(m as isize);
                                                    i2 = i - *(*CGlobals::SindC.offset(n as isize))
                                                        .offset(m as isize);
                                                    i3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                                        .offset(i as isize);
                                                    j3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                                        .offset(j2 as isize);
                                                    k = *(*conv_ind2.offset(i3 as isize))
                                                        .offset(j3 as isize);
                                                    *Tx.offset(k as isize) = Port_c(
                                                        Port_cmul(
                                                            weight,
                                                            *(*(*(*CGlobals::ICx
                                                                .offset(n as isize))
                                                            .offset(m as isize))
                                                            .offset(i2 as isize))
                                                            .offset(j as isize),
                                                        )
                                                        .r,
                                                        0.0f64,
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
                        m += 1;
                    }
                }
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    mp = mpmax;
    'port_c_scope_17210: {
        m = 0 as ::core::ffi::c_int;
        while m < mp {
            'port_c_scope_19476: {
                'port_c_scope_19477: {
                    i = *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                        .offset(m as isize);
                    while i
                        <= *(*CGlobals::EindB.offset(0 as ::core::ffi::c_int as isize))
                            .offset(m as isize)
                    {
                        'port_c_scope_19481: {
                            'port_c_scope_19482: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *(*CGlobals::Anum.offset(m as isize)).offset(
                                    (i - *(*CGlobals::SindB
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(m as isize))
                                        as isize,
                                ) {
                                    'port_c_scope_19486: {
                                        j1 = *(*(*CGlobals::Ai.offset(m as isize)).offset(
                                            (i - *(*CGlobals::SindB
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(m as isize))
                                                as isize,
                                        ))
                                        .offset(j as isize);
                                        j2 = j1
                                            + *(*CGlobals::SindB
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(m as isize);
                                        i2 = i - *(*CGlobals::SindB
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize);
                                        i3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                            .offset(i as isize);
                                        j3 = *(*CGlobals::Index_BC.offset(nl as isize))
                                            .offset(j2 as isize);
                                        k = *(*conv_ind2.offset(i3 as isize)).offset(j3 as isize);
                                        *Tx.offset(k as isize) = Port_c(
                                            Port_cmul(
                                                weight,
                                                *(*(*CGlobals::IAx.offset(m as isize))
                                                    .offset(i2 as isize))
                                                .offset(j as isize),
                                            )
                                            .r,
                                            0.0f64,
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
            m += 1;
        }
    }
    if strcasecmp(
        mode,
        b"contour\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_19182: {
            'port_c_scope_19387: {
                i = 0 as ::core::ffi::c_int;
                while i < TNZE {
                    'port_c_scope_19391: {
                        row = *conv_index_row.offset(i as isize);
                        col = *conv_index_col.offset(i as isize);
                        k = *(*conv_ind2.offset(row as isize)).offset(col as isize);
                        *(*DMall.offset(spin as isize)).offset(i as isize) = Port_rcadd(
                            *(*DMall.offset(spin as isize)).offset(i as isize),
                            *Tx.offset(k as isize),
                        )
                        .r;
                    }
                    i += 1;
                }
            }
        }
    } else if strcasecmp(
        mode,
        b"retarded\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_19185: {
            sum = 0.0f64;
            'port_c_scope_19285: {
                i = 0 as ::core::ffi::c_int;
                while i < TNZE {
                    'port_c_scope_19303: {
                        row = *conv_index_row.offset(i as isize);
                        col = *conv_index_col.offset(i as isize);
                        k = *(*conv_ind2.offset(row as isize)).offset(col as isize);
                        sum = Port_rcadd(
                            sum,
                            Port_crmul(*Tx.offset(k as isize), *Sall.offset(i as isize)),
                        )
                        .r;
                    }
                    i += 1;
                }
            }
            *(*WRG.offset(spin as isize)).offset(Epoint as isize) = sum;
        }
    } else if strcasecmp(mode, b"force\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_19188: {
            'port_c_scope_19189: {
                i = 0 as ::core::ffi::c_int;
                while i < TNZE {
                    'port_c_scope_19193: {
                        row = *conv_index_row.offset(i as isize);
                        col = *conv_index_col.offset(i as isize);
                        k = *(*conv_ind2.offset(row as isize)).offset(col as isize);
                        *(*DMall.offset(spin as isize)).offset(i as isize) = Port_rcadd(
                            *(*DMall.offset(spin as isize)).offset(i as isize),
                            *Tx.offset(k as isize),
                        )
                        .r;
                    }
                    i += 1;
                }
            }
        }
    }
    dtime(&raw mut etime);
    time6 = etime - stime;
    if (0 as ::core::ffi::c_int) < measure_time {
        'port_c_scope_18763: {
            printf(
                b"OND myid=%2d numop1=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                numop1,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND myid=%2d numop2=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                numop2,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time1 =%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time1a=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1a,
            );
            fflush(CGlobals::stdout);
            printf(
                b"ONDtime1a0=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1a0,
            );
            fflush(CGlobals::stdout);
            printf(
                b"ONDtime1a1=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1a1,
            );
            fflush(CGlobals::stdout);
            printf(
                b"ONDtime1a2=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1a2,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time1b=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1b,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time1c=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1c,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time1d=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1d,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time2 =%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time2,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time3 =%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time3,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time31=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time31,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time32=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time32,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time33=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time33,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time34=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time34,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time4 =%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time4,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time41=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time41,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time42=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time42,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time5 =%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time5,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time51=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time51,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time52=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time52,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time53=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time53,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time54=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time54,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND time55=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time55,
            );
            fflush(CGlobals::stdout);
            printf(
                b"OND myid=%2d time6 =%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                time6,
            );
            fflush(CGlobals::stdout);
        }
    }
    free(Row2ID as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    'port_c_scope_17218: {
        i = 0 as ::core::ffi::c_int;
        while i < max_nsc {
            'port_c_scope_18721: {
                free(*CGlobals::Q0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Q0 as *mut ::core::ffi::c_void);
    'port_c_scope_17220: {
        i = 0 as ::core::ffi::c_int;
        while i < max_nsc {
            'port_c_scope_18691: {
                free(*CGlobals::Q1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Q1 as *mut ::core::ffi::c_void);
    free(CGlobals::VvecTmp as *mut ::core::ffi::c_void);
    free(CGlobals::ISTmp as *mut ::core::ffi::c_void);
    'port_c_scope_17224: {
        i = 0 as ::core::ffi::c_int;
        while i < max_nsc {
            'port_c_scope_18646: {
                free(*CGlobals::Vvec.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Vvec as *mut ::core::ffi::c_void);
    'port_c_scope_17226: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_18616: {
                free(*CGlobals::Vvec2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Vvec2 as *mut ::core::ffi::c_void);
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17229: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_18542: {
                'port_c_scope_18543: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_18565: {
                            free(
                                *(*CGlobals::Lvec[0 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        m += 1;
                    }
                }
                free(
                    *CGlobals::Lvec[0 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    free(CGlobals::Lvec[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17232: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_18466: {
                'port_c_scope_18467: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_18489: {
                            free(
                                *(*CGlobals::Lvec[1 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        m += 1;
                    }
                }
                free(
                    *CGlobals::Lvec[1 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    free(CGlobals::Lvec[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    'port_c_scope_17234: {
        m = 0 as ::core::ffi::c_int;
        while m < mpmax {
            'port_c_scope_18285: {
                nsa = *(*CGlobals::EindB.offset(0 as ::core::ffi::c_int as isize))
                    .offset(m as isize)
                    - *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                        .offset(m as isize)
                    + 1 as ::core::ffi::c_int;
                'port_c_scope_18287: {
                    i = *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                        .offset(m as isize);
                    while i
                        <= *(*CGlobals::EindB.offset(0 as ::core::ffi::c_int as isize))
                            .offset(m as isize)
                    {
                        'port_c_scope_18335: {
                            i2 = i - *(*CGlobals::SindB.offset(0 as ::core::ffi::c_int as isize))
                                .offset(m as isize);
                            free(*(*CGlobals::Ai.offset(m as isize)).offset(i2 as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*CGlobals::Ax.offset(m as isize)).offset(i2 as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*CGlobals::IAx.offset(m as isize)).offset(i2 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*CGlobals::Ai.offset(m as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::Ax.offset(m as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::IAx.offset(m as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::Anum.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(CGlobals::Ai as *mut ::core::ffi::c_void);
    free(CGlobals::Ax as *mut ::core::ffi::c_void);
    free(CGlobals::IAx as *mut ::core::ffi::c_void);
    free(CGlobals::Anum as *mut ::core::ffi::c_void);
    'port_c_scope_17239: {
        m = 0 as ::core::ffi::c_int;
        while m < mpmax {
            'port_c_scope_18234: {
                free(*CGlobals::IA.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(CGlobals::IA as *mut ::core::ffi::c_void);
    free(CGlobals::IA0 as *mut ::core::ffi::c_void);
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17243: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_18159: {
                'port_c_scope_18160: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_18179: {
                            free(*(*CGlobals::IS.offset(n as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        m += 1;
                    }
                }
                free(*CGlobals::IS.offset(n as isize) as *mut ::core::ffi::c_void);
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    free(CGlobals::IS as *mut ::core::ffi::c_void);
    mp = mpmax / 2 as ::core::ffi::c_int;
    'port_c_scope_17246: {
        n = 0 as ::core::ffi::c_int;
        while n < nl {
            'port_c_scope_17435: {
                'port_c_scope_17436: {
                    m = 0 as ::core::ffi::c_int;
                    while m < mp {
                        'port_c_scope_17602: {
                            'port_c_scope_17603: {
                                i = *(*CGlobals::SindC.offset(n as isize)).offset(m as isize);
                                while i <= *(*CGlobals::EindC.offset(n as isize)).offset(m as isize)
                                {
                                    'port_c_scope_17812: {
                                        free(
                                            *(*(*CGlobals::IBx[0 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::IBx[1 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::ICx.offset(n as isize))
                                                .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::Bx[0 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::Bx[1 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::Cx.offset(n as isize))
                                                .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::Bi[0 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::Bi[1 as ::core::ffi::c_int as usize]
                                                .offset(n as isize))
                                            .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*CGlobals::Ci.offset(n as isize))
                                                .offset(m as isize))
                                            .offset(
                                                (i - *(*CGlobals::SindC.offset(n as isize))
                                                    .offset(m as isize))
                                                    as isize,
                                            )
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::IBx[0 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(
                                *(*CGlobals::IBx[1 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(*(*CGlobals::ICx.offset(n as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                            free(
                                *(*CGlobals::Bx[0 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(
                                *(*CGlobals::Bx[1 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(*(*CGlobals::Cx.offset(n as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                            free(
                                *(*CGlobals::Bi[0 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(
                                *(*CGlobals::Bi[1 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(*(*CGlobals::Ci.offset(n as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                            free(
                                *(*CGlobals::Bnum[0 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(
                                *(*CGlobals::Bnum[1 as ::core::ffi::c_int as usize]
                                    .offset(n as isize))
                                .offset(m as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                            free(*(*CGlobals::Cnum.offset(n as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        m += 1;
                    }
                }
                free(
                    *CGlobals::IBx[0 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(
                    *CGlobals::IBx[1 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(*CGlobals::ICx.offset(n as isize) as *mut ::core::ffi::c_void);
                free(
                    *CGlobals::Bx[0 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(
                    *CGlobals::Bx[1 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(*CGlobals::Cx.offset(n as isize) as *mut ::core::ffi::c_void);
                free(
                    *CGlobals::Bi[0 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(
                    *CGlobals::Bi[1 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(*CGlobals::Ci.offset(n as isize) as *mut ::core::ffi::c_void);
                free(
                    *CGlobals::Bnum[0 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(
                    *CGlobals::Bnum[1 as ::core::ffi::c_int as usize].offset(n as isize)
                        as *mut ::core::ffi::c_void,
                );
                free(*CGlobals::Cnum.offset(n as isize) as *mut ::core::ffi::c_void);
                mp /= 2 as ::core::ffi::c_int;
            }
            n += 1;
        }
    }
    free(CGlobals::IBx[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::IBx[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::ICx as *mut ::core::ffi::c_void);
    free(CGlobals::Bx[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::Bx[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::Cx as *mut ::core::ffi::c_void);
    free(CGlobals::Bi[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::Bi[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::Ci as *mut ::core::ffi::c_void);
    free(CGlobals::Bnum[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::Bnum[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::Cnum as *mut ::core::ffi::c_void);
    free(CGlobals::invp as *mut ::core::ffi::c_void);
    free(Ti as *mut ::core::ffi::c_void);
    free(Tx as *mut ::core::ffi::c_void);
    free(Tp as *mut ::core::ffi::c_void);
    free(Tp0 as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(stat_send as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn qsort_complex(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_long,
    mut b: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_long = 0;
    let mut AB: *mut clists = ::core::ptr::null_mut::<clists>();
    AB = malloc((::core::mem::size_of::<clists>() as size_t).wrapping_mul(n as size_t))
        as *mut clists;
    'port_c_scope_45361: {
        i = 0 as ::core::ffi::c_long;
        while i < n {
            'port_c_scope_45468: {
                (*AB.offset(i as isize)).a = *a.offset(i as isize);
                (*AB.offset(i as isize)).b = *b.offset(i as isize);
            }
            i += 1;
        }
    }
    qsort(
        AB as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<clists>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const clists, *const clists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            clists_cmp as unsafe extern "C" fn(*const clists, *const clists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_45363: {
        i = 0 as ::core::ffi::c_long;
        while i < n {
            'port_c_scope_45378: {
                *a.offset(i as isize) = (*AB.offset(i as isize)).a;
                *b.offset(i as isize) = (*AB.offset(i as isize)).b;
            }
            i += 1;
        }
    }
    free(AB as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn clists_cmp(mut x: *const clists, mut y: *const clists) -> ::core::ffi::c_int {
    return if (*x).a < (*y).a {
        -(1 as ::core::ffi::c_int)
    } else if (*y).a < (*x).a {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
}
unsafe extern "C" fn Cluster_collinear_ON2_Force(
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Epoint: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut ni: ::core::ffi::c_int = 0;
    let mut nj: ::core::ffi::c_int = 0;
    let mut TNZE: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut tnum: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut num4: ::core::ffi::c_int = 0;
    let mut loop1: ::core::ffi::c_int = 0;
    let mut Nloop1: ::core::ffi::c_int = 0;
    let mut Nmat: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut NEV: ::core::ffi::c_int = 0;
    let mut imax: ::core::ffi::c_int = 0;
    let mut NZE: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut PZE: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Hall: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Sall: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EDMall: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut eval: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut evec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut WRG: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut eachsum: ::core::ffi::c_double = 0.;
    let mut totalsum: ::core::ffi::c_double = 0.;
    let mut pChemP: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ymax: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut totalsum1: ::core::ffi::c_double = 0.;
    let mut f0: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut y0: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Trial_ChemP: ::core::ffi::c_double = 0.;
    let mut dE_step: ::core::ffi::c_double = 0.;
    let mut cTrial_ChemP: ::core::ffi::c_double = 0.;
    let mut ChemP0: ::core::ffi::c_double = 0.;
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut po: ::core::ffi::c_int = 0;
    let mut po3: ::core::ffi::c_int = 0;
    let mut po4: ::core::ffi::c_int = 0;
    let mut po6: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut free_flag: ::core::ffi::c_int = 0;
    let mut num_loop: ::core::ffi::c_int = 0;
    let mut end_flag: ::core::ffi::c_int = 0;
    let mut Depth_Level: ::core::ffi::c_int = 0;
    let mut Number_Division: ::core::ffi::c_int = 0;
    let mut conv_index_row: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut conv_index_col: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut conv_ind2: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut myworld2B: ::core::ffi::c_int = 0;
    let mut numprocs2B: ::core::ffi::c_int = 0;
    let mut myid2B: ::core::ffi::c_int = 0;
    let mut Num_Comm_World2B: ::core::ffi::c_int = 0;
    let mut NPROCS_ID2B: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD2B: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World2B: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID2B: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD2B: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    if (0 as ::core::ffi::c_int) < measure_time {
        dtime(&raw mut stime);
    }
    Num_Comm_World1 = SpinP_switch + 1 as ::core::ffi::c_int;
    NPROCS_ID1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Comm_World1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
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
        (::core::mem::size_of::<MPI_Comm>() as size_t).wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut MPI_Comm;
    Make_Comm_Worlds(
        CGlobals::mpi_comm_level1,
        myid,
        numprocs,
        Num_Comm_World1,
        &raw mut myworld1,
        MPI_CommWD1,
        NPROCS_ID1,
        Comm_World1,
        NPROCS_WD1,
        Comm_World_StartID1,
    );
    Nmat = 0 as ::core::ffi::c_int;
    'port_c_scope_11039: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_34693: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                Nmat += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    TZ = 0.0f64;
    'port_c_scope_11041: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_34655: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    TNZE = 0 as ::core::ffi::c_int;
    'port_c_scope_11043: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_34561: {
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                nj = 0 as ::core::ffi::c_int;
                'port_c_scope_34564: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_34582: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            nj += *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                        }
                        h_AN += 1;
                    }
                }
                TNZE += *CGlobals::Spe_Total_NO.offset(Cwan as isize) * nj;
            }
            Gc_AN += 1;
        }
    }
    WRG = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11045: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_34492: {
                let fresh0 = &raw mut *WRG.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::ON2_Npoles_f as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_34494: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::ON2_Npoles_f {
                        *(*WRG.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    conv_ind2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_11047: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_34453: {
                let fresh1 = &raw mut *conv_ind2.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Nmat as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    EDMall = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11049: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_34384: {
                let fresh2 = &raw mut *EDMall.offset(spin as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(TNZE as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_34386: {
                    i = 0 as ::core::ffi::c_int;
                    while i < TNZE {
                        *(*EDMall.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    Hall = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11051: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_34339: {
                let fresh3 = &raw mut *Hall.offset(spin as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(TNZE as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    Sall = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(TNZE as size_t),
    ) as *mut ::core::ffi::c_double;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_11055: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_34271: {
                *MP.offset(i as isize) = Anum;
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    conv_index_row = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(TNZE as size_t),
    ) as *mut ::core::ffi::c_int;
    conv_index_col = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(TNZE as size_t),
    ) as *mut ::core::ffi::c_int;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    *My_NZeros.offset(myid as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_11062: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_34100: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_34105: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_34122: {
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
    'port_c_scope_11063: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_34065: {
                MPI_Bcast(
                    My_NZeros.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_INT,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    tnum = 0 as ::core::ffi::c_int;
    'port_c_scope_11065: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_34040: {
                tnum += *My_NZeros.offset(ID as isize);
            }
            ID += 1;
        }
    }
    *is1.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    *ie1.offset(0 as ::core::ffi::c_int as isize) =
        *My_NZeros.offset(0 as ::core::ffi::c_int as isize) - 1 as ::core::ffi::c_int;
    'port_c_scope_11068: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_33971: {
                *is1.offset(ID as isize) =
                    *ie1.offset((ID - 1 as ::core::ffi::c_int) as isize) + 1 as ::core::ffi::c_int;
                *ie1.offset(ID as isize) = *is1.offset(ID as isize)
                    + *My_NZeros.offset(ID as isize)
                    - 1 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_11069: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_33740: {
                k = *is1.offset(myid as isize);
                'port_c_scope_33742: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_33806: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_33810: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_33814: {
                                        'port_c_scope_33815: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_33819: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    'port_c_scope_33823: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_33827: {
                                                                *(*Hall.offset(spin as isize))
                                                                    .offset(k as isize) =
                                                                    *(*(*(*(*nh
                                                                        .offset(spin as isize))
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
                MPI_Barrier(CGlobals::mpi_comm_level1);
                'port_c_scope_33744: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_33748: {
                            k = *is1.offset(ID as isize);
                            MPI_Bcast(
                                (*Hall.offset(spin as isize)).offset(k as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                *My_NZeros.offset(ID as isize),
                                MPI_DOUBLE,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        ID += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    k = *is1.offset(myid as isize);
    'port_c_scope_11071: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_33591: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_33595: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_33599: {
                            'port_c_scope_33600: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_33604: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_33608: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_33612: {
                                                    *Sall.offset(k as isize) = *(*(*(*CntOLP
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_11073: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_33537: {
                k = *is1.offset(ID as isize);
                MPI_Bcast(
                    Sall.offset(k as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    *My_NZeros.offset(ID as isize),
                    MPI_DOUBLE,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    k = *is1.offset(myid as isize);
    'port_c_scope_11075: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_33377: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_33381: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_33385: {
                            'port_c_scope_33386: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_33390: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_33394: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_33398: {
                                                    *conv_index_row.offset(k as isize) =
                                                        *MP.offset(GA_AN as isize) + i
                                                            - 1 as ::core::ffi::c_int;
                                                    *conv_index_col.offset(k as isize) =
                                                        *MP.offset(GB_AN as isize) + j
                                                            - 1 as ::core::ffi::c_int;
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
    'port_c_scope_11076: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_33328: {
                k = *is1.offset(ID as isize);
                MPI_Bcast(
                    conv_index_row.offset(k as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    *My_NZeros.offset(ID as isize),
                    MPI_INT,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    'port_c_scope_11077: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_33277: {
                k = *is1.offset(ID as isize);
                MPI_Bcast(
                    conv_index_col.offset(k as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    *My_NZeros.offset(ID as isize),
                    MPI_INT,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    NZE = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut ::core::ffi::c_int;
    PZE = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_11080: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_33226: {
                *NZE.offset(i as isize) = 0 as ::core::ffi::c_int;
                *PZE.offset(i as isize) = -(1 as ::core::ffi::c_int);
            }
            i += 1;
        }
    }
    'port_c_scope_11081: {
        k = 0 as ::core::ffi::c_int;
        while k < TNZE {
            'port_c_scope_33179: {
                i = *conv_index_row.offset(k as isize);
                let fresh4 = &raw mut *NZE.offset(i as isize);
                *fresh4 += 1;
                if *PZE.offset(i as isize) == -(1 as ::core::ffi::c_int) {
                    *PZE.offset(i as isize) = k;
                }
            }
            k += 1;
        }
    }
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    if (0 as ::core::ffi::c_int) < measure_time {
        'port_c_scope_33131: {
            dtime(&raw mut etime);
            printf(
                b"myid=%2d OND_Solver time1=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    free_flag = 0 as ::core::ffi::c_int;
    Nested_Dissection(
        free_flag,
        Nmat,
        MP,
        &raw mut Depth_Level,
        &raw mut Number_Division,
    );
    MPI_Barrier(CGlobals::mpi_comm_level1);
    Nloop1 = (SpinP_switch + 1 as ::core::ffi::c_int) * CGlobals::ON2_Npoles_f;
    if Nloop1 <= numprocs {
        'port_c_scope_32956: {
            Num_Comm_World2B = Nloop1;
            NPROCS_ID2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
            ) as *mut ::core::ffi::c_int;
            NPROCS_WD2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(Num_Comm_World2B as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World_StartID2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(Num_Comm_World2B as size_t),
            ) as *mut ::core::ffi::c_int;
            MPI_CommWD2B = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(Num_Comm_World2B as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid,
                numprocs,
                Num_Comm_World2B,
                &raw mut myworld2B,
                MPI_CommWD2B,
                NPROCS_ID2B,
                Comm_World2B,
                NPROCS_WD2B,
                Comm_World_StartID2B,
            );
            MPI_Comm_size(*MPI_CommWD2B.offset(myworld2B as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2B.offset(myworld2B as isize), &raw mut myid2);
        }
    } else {
        'port_c_scope_32957: {
            numprocs2 = 1 as ::core::ffi::c_int;
            myid2 = 0 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_11090: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_32919: {
                'port_c_scope_32920: {
                    i = 0 as ::core::ffi::c_int;
                    while i < TNZE {
                        *(*EDMall.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if Nloop1 <= numprocs {
        'port_c_scope_16944: {
            loop1 = myworld2B;
            spin = loop1 / CGlobals::ON2_Npoles_f;
            Epoint = loop1 - spin * CGlobals::ON2_Npoles_f;
            OND_Solver(
                b"force\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                myid,
                numprocs,
                myid2,
                numprocs2,
                Nloop1,
                *MPI_CommWD2B.offset(myworld2B as isize),
                spin,
                Epoint,
                0.0f64,
                Nmat,
                NZE,
                PZE,
                Depth_Level,
                Number_Division,
                CGlobals::ChemP,
                Hall,
                Sall,
                EDMall,
                WRG,
                conv_index_row,
                conv_index_col,
                conv_ind2,
                TNZE,
            );
        }
    } else {
        'port_c_scope_16945: {
            'port_c_scope_16946: {
                loop1 = myid;
                while loop1 < Nloop1 {
                    'port_c_scope_16950: {
                        spin = loop1 / CGlobals::ON2_Npoles_f;
                        Epoint = loop1 - spin * CGlobals::ON2_Npoles_f;
                        OND_Solver(
                            b"force\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            myid,
                            numprocs,
                            myid2,
                            numprocs2,
                            Nloop1,
                            CGlobals::mpi_comm_level1,
                            spin,
                            Epoint,
                            0.0f64,
                            Nmat,
                            NZE,
                            PZE,
                            Depth_Level,
                            Number_Division,
                            CGlobals::ChemP,
                            Hall,
                            Sall,
                            EDMall,
                            WRG,
                            conv_index_row,
                            conv_index_col,
                            conv_ind2,
                            TNZE,
                        );
                    }
                    loop1 += numprocs;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_11093: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_16717: {
                MPI_Allreduce(
                    (*EDMall.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    Sall.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    TNZE,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                k = *is1.offset(myid as isize);
                'port_c_scope_16720: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_16724: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_16728: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_16732: {
                                        'port_c_scope_16733: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_16737: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    'port_c_scope_16741: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_16745: {
                                                                *(*(*(*(*EDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *Sall.offset(k as isize);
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
            }
            spin += 1;
        }
    }
    free_flag = 1 as ::core::ffi::c_int;
    Nested_Dissection(
        free_flag,
        Nmat,
        MP,
        &raw mut Depth_Level,
        &raw mut Number_Division,
    );
    free(is1 as *mut ::core::ffi::c_void);
    free(NZE as *mut ::core::ffi::c_void);
    free(PZE as *mut ::core::ffi::c_void);
    'port_c_scope_11099: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_11396: {
                free(*WRG.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(WRG as *mut ::core::ffi::c_void);
    'port_c_scope_11101: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_11364: {
                free(*conv_ind2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(conv_ind2 as *mut ::core::ffi::c_void);
    'port_c_scope_11103: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_11331: {
                free(*EDMall.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EDMall as *mut ::core::ffi::c_void);
    'port_c_scope_11105: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_11297: {
                free(*Hall.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Hall as *mut ::core::ffi::c_void);
    free(Sall as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    free(conv_index_row as *mut ::core::ffi::c_void);
    free(conv_index_col as *mut ::core::ffi::c_void);
    if Num_Comm_World1 <= numprocs {
        'port_c_scope_11242: {
            MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
        }
    }
    free(NPROCS_ID1 as *mut ::core::ffi::c_void);
    free(Comm_World1 as *mut ::core::ffi::c_void);
    free(NPROCS_WD1 as *mut ::core::ffi::c_void);
    free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
    free(MPI_CommWD1 as *mut ::core::ffi::c_void);
    if Nloop1 <= numprocs {
        'port_c_scope_11146: {
            MPI_Comm_free(MPI_CommWD2B.offset(myworld2B as isize) as *mut MPI_Comm);
            free(NPROCS_ID2B as *mut ::core::ffi::c_void);
            free(Comm_World2B as *mut ::core::ffi::c_void);
            free(NPROCS_WD2B as *mut ::core::ffi::c_void);
            free(Comm_World_StartID2B as *mut ::core::ffi::c_void);
            free(MPI_CommWD2B as *mut ::core::ffi::c_void);
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
unsafe extern "C" fn Cluster_collinear_ON2_Iter(
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Epoint: ::core::ffi::c_int = 0;
    let mut column: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut ni: ::core::ffi::c_int = 0;
    let mut nj: ::core::ffi::c_int = 0;
    let mut TNZE: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut tnum: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut num4: ::core::ffi::c_int = 0;
    let mut loop1: ::core::ffi::c_int = 0;
    let mut Nloop1: ::core::ffi::c_int = 0;
    let mut Nmat: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut NEV: ::core::ffi::c_int = 0;
    let mut imax: ::core::ffi::c_int = 0;
    let mut NZE: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut PZE: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Hall: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Sall: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut DMall: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut eval: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut evec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut WRG: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut eachsum: ::core::ffi::c_double = 0.;
    let mut totalsum: ::core::ffi::c_double = 0.;
    let mut pChemP: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ymax: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut totalsum1: ::core::ffi::c_double = 0.;
    let mut f0: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut y0: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Trial_ChemP: ::core::ffi::c_double = 0.;
    let mut dE_step: ::core::ffi::c_double = 0.;
    let mut cTrial_ChemP: ::core::ffi::c_double = 0.;
    let mut ChemP0: ::core::ffi::c_double = 0.;
    let mut x3: ::core::ffi::c_double = 0.;
    let mut y3: ::core::ffi::c_double = 0.;
    let mut startE: ::core::ffi::c_double = 0.;
    let mut Real_Ene: ::core::ffi::c_double = 0.0f64;
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    static mut pTrial_ChemP: [::core::ffi::c_double; 4] = [0.; 4];
    static mut pDiff_Num: [::core::ffi::c_double; 5] = [0.; 5];
    static mut DeltaMu: [::core::ffi::c_double; 7] = [0.; 7];
    static mut DeltaN: [::core::ffi::c_double; 3] = [0.; 3];
    static mut DeltaNp: [::core::ffi::c_double; 3] = [0.; 3];
    let mut po: ::core::ffi::c_int = 0;
    let mut po3: ::core::ffi::c_int = 0;
    let mut po4: ::core::ffi::c_int = 0;
    let mut po6: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut free_flag: ::core::ffi::c_int = 0;
    let mut num_loop: ::core::ffi::c_int = 0;
    let mut end_flag: ::core::ffi::c_int = 0;
    let mut Depth_Level: ::core::ffi::c_int = 0;
    let mut Number_Division: ::core::ffi::c_int = 0;
    let mut conv_index_row: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut conv_index_col: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut conv_ind2: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut myworld2B: ::core::ffi::c_int = 0;
    let mut numprocs2B: ::core::ffi::c_int = 0;
    let mut myid2B: ::core::ffi::c_int = 0;
    let mut Num_Comm_World2B: ::core::ffi::c_int = 0;
    let mut NPROCS_ID2B: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD2B: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World2B: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID2B: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD2B: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    if (0 as ::core::ffi::c_int) < measure_time {
        dtime(&raw mut stime);
    }
    Num_Comm_World1 = SpinP_switch + 1 as ::core::ffi::c_int;
    NPROCS_ID1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Comm_World1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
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
        (::core::mem::size_of::<MPI_Comm>() as size_t).wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut MPI_Comm;
    Make_Comm_Worlds(
        CGlobals::mpi_comm_level1,
        myid,
        numprocs,
        Num_Comm_World1,
        &raw mut myworld1,
        MPI_CommWD1,
        NPROCS_ID1,
        Comm_World1,
        NPROCS_WD1,
        Comm_World_StartID1,
    );
    Nmat = 0 as ::core::ffi::c_int;
    'port_c_scope_34988: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_42222: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                Nmat += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    TZ = 0.0f64;
    'port_c_scope_34990: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_42185: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    TNZE = 0 as ::core::ffi::c_int;
    'port_c_scope_34992: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_42091: {
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                nj = 0 as ::core::ffi::c_int;
                'port_c_scope_42094: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_42112: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            nj += *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                        }
                        h_AN += 1;
                    }
                }
                TNZE += *CGlobals::Spe_Total_NO.offset(Cwan as isize) * nj;
            }
            Gc_AN += 1;
        }
    }
    WRG = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_34994: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_42022: {
                let fresh72 = &raw mut *WRG.offset(spin as isize);
                *fresh72 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::ON2_Npoles as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_42024: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::ON2_Npoles {
                        *(*WRG.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    conv_ind2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_34996: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_41983: {
                let fresh73 = &raw mut *conv_ind2.offset(i as isize);
                *fresh73 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Nmat as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    DMall = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_34998: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_41914: {
                let fresh74 = &raw mut *DMall.offset(spin as isize);
                *fresh74 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(TNZE as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_41916: {
                    i = 0 as ::core::ffi::c_int;
                    while i < TNZE {
                        *(*DMall.offset(spin as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    Hall = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_35000: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_41869: {
                let fresh75 = &raw mut *Hall.offset(spin as isize);
                *fresh75 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(TNZE as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    Sall = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(TNZE as size_t),
    ) as *mut ::core::ffi::c_double;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_35004: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_41801: {
                *MP.offset(i as isize) = Anum;
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    conv_index_row = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(TNZE as size_t),
    ) as *mut ::core::ffi::c_int;
    conv_index_col = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(TNZE as size_t),
    ) as *mut ::core::ffi::c_int;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    *My_NZeros.offset(myid as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_35011: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_41630: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_41635: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_41652: {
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
    'port_c_scope_35012: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_41595: {
                MPI_Bcast(
                    My_NZeros.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_INT,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    tnum = 0 as ::core::ffi::c_int;
    'port_c_scope_35014: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_41570: {
                tnum += *My_NZeros.offset(ID as isize);
            }
            ID += 1;
        }
    }
    *is1.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    *ie1.offset(0 as ::core::ffi::c_int as isize) =
        *My_NZeros.offset(0 as ::core::ffi::c_int as isize) - 1 as ::core::ffi::c_int;
    'port_c_scope_35017: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_41501: {
                *is1.offset(ID as isize) =
                    *ie1.offset((ID - 1 as ::core::ffi::c_int) as isize) + 1 as ::core::ffi::c_int;
                *ie1.offset(ID as isize) = *is1.offset(ID as isize)
                    + *My_NZeros.offset(ID as isize)
                    - 1 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_35018: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_41270: {
                k = *is1.offset(myid as isize);
                'port_c_scope_41272: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_41336: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_41340: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_41344: {
                                        'port_c_scope_41345: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_41349: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    'port_c_scope_41353: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_41357: {
                                                                *(*Hall.offset(spin as isize))
                                                                    .offset(k as isize) =
                                                                    *(*(*(*(*nh
                                                                        .offset(spin as isize))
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
                MPI_Barrier(CGlobals::mpi_comm_level1);
                'port_c_scope_41274: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs {
                        'port_c_scope_41278: {
                            k = *is1.offset(ID as isize);
                            MPI_Bcast(
                                (*Hall.offset(spin as isize)).offset(k as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                *My_NZeros.offset(ID as isize),
                                MPI_DOUBLE,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        ID += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    k = *is1.offset(myid as isize);
    'port_c_scope_35020: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_41121: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_41125: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_41129: {
                            'port_c_scope_41130: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_41134: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_41138: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_41142: {
                                                    *Sall.offset(k as isize) = *(*(*(*CntOLP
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_35022: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_41067: {
                k = *is1.offset(ID as isize);
                MPI_Bcast(
                    Sall.offset(k as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    *My_NZeros.offset(ID as isize),
                    MPI_DOUBLE,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    k = *is1.offset(myid as isize);
    'port_c_scope_35024: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_40907: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_40911: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_40915: {
                            'port_c_scope_40916: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_40920: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_40924: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_40928: {
                                                    *conv_index_row.offset(k as isize) =
                                                        *MP.offset(GA_AN as isize) + i
                                                            - 1 as ::core::ffi::c_int;
                                                    *conv_index_col.offset(k as isize) =
                                                        *MP.offset(GB_AN as isize) + j
                                                            - 1 as ::core::ffi::c_int;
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
    'port_c_scope_35025: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_40858: {
                k = *is1.offset(ID as isize);
                MPI_Bcast(
                    conv_index_row.offset(k as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    *My_NZeros.offset(ID as isize),
                    MPI_INT,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    'port_c_scope_35026: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_40808: {
                k = *is1.offset(ID as isize);
                MPI_Bcast(
                    conv_index_col.offset(k as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    *My_NZeros.offset(ID as isize),
                    MPI_INT,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    NZE = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut ::core::ffi::c_int;
    PZE = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(Nmat as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_35029: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_40757: {
                *NZE.offset(i as isize) = 0 as ::core::ffi::c_int;
                *PZE.offset(i as isize) = -(1 as ::core::ffi::c_int);
            }
            i += 1;
        }
    }
    'port_c_scope_35030: {
        k = 0 as ::core::ffi::c_int;
        while k < TNZE {
            'port_c_scope_40710: {
                i = *conv_index_row.offset(k as isize);
                let fresh76 = &raw mut *NZE.offset(i as isize);
                *fresh76 += 1;
                if *PZE.offset(i as isize) == -(1 as ::core::ffi::c_int) {
                    *PZE.offset(i as isize) = k;
                }
            }
            k += 1;
        }
    }
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    if (0 as ::core::ffi::c_int) < measure_time {
        'port_c_scope_40665: {
            dtime(&raw mut etime);
            printf(
                b"myid=%2d OND_Solver time1=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                etime - stime,
            );
            fflush(CGlobals::stdout);
        }
    }
    free_flag = 0 as ::core::ffi::c_int;
    Nested_Dissection(
        free_flag,
        Nmat,
        MP,
        &raw mut Depth_Level,
        &raw mut Number_Division,
    );
    MPI_Barrier(CGlobals::mpi_comm_level1);
    Nloop1 = (SpinP_switch + 1 as ::core::ffi::c_int) * CGlobals::ON2_Npoles;
    if Nloop1 <= numprocs {
        'port_c_scope_40505: {
            Num_Comm_World2B = Nloop1;
            NPROCS_ID2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
            ) as *mut ::core::ffi::c_int;
            NPROCS_WD2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(Num_Comm_World2B as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World_StartID2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(Num_Comm_World2B as size_t),
            ) as *mut ::core::ffi::c_int;
            MPI_CommWD2B = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(Num_Comm_World2B as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid,
                numprocs,
                Num_Comm_World2B,
                &raw mut myworld2B,
                MPI_CommWD2B,
                NPROCS_ID2B,
                Comm_World2B,
                NPROCS_WD2B,
                Comm_World_StartID2B,
            );
            MPI_Comm_size(*MPI_CommWD2B.offset(myworld2B as isize), &raw mut numprocs2);
            MPI_Comm_rank(*MPI_CommWD2B.offset(myworld2B as isize), &raw mut myid2);
        }
    } else {
        'port_c_scope_40506: {
            numprocs2 = 1 as ::core::ffi::c_int;
            myid2 = 0 as ::core::ffi::c_int;
        }
    }
    end_flag = 0 as ::core::ffi::c_int;
    num_loop = 1 as ::core::ffi::c_int;
    Trial_ChemP = CGlobals::ChemP;
    loop {
        'port_c_scope_35909: {
            'port_c_scope_35920: {
                spin = 0 as ::core::ffi::c_int;
                while spin < SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_40458: {
                        'port_c_scope_40459: {
                            i = 0 as ::core::ffi::c_int;
                            while i < TNZE {
                                *(*DMall.offset(spin as isize)).offset(i as isize) = 0.0f64;
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if (0 as ::core::ffi::c_int) < measure_time {
                dtime(&raw mut stime);
            }
            if Nloop1 <= numprocs {
                'port_c_scope_40271: {
                    loop1 = myworld2B;
                    spin = loop1 / CGlobals::ON2_Npoles;
                    Epoint = loop1 - spin * CGlobals::ON2_Npoles;
                    OND_Solver(
                        b"contour\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        myid,
                        numprocs,
                        myid2,
                        numprocs2,
                        Nloop1,
                        *MPI_CommWD2B.offset(myworld2B as isize),
                        spin,
                        Epoint,
                        Real_Ene,
                        Nmat,
                        NZE,
                        PZE,
                        Depth_Level,
                        Number_Division,
                        Trial_ChemP,
                        Hall,
                        Sall,
                        DMall,
                        WRG,
                        conv_index_row,
                        conv_index_col,
                        conv_ind2,
                        TNZE,
                    );
                }
            } else {
                'port_c_scope_40272: {
                    'port_c_scope_40273: {
                        loop1 = myid;
                        while loop1 < Nloop1 {
                            'port_c_scope_40277: {
                                spin = loop1 / CGlobals::ON2_Npoles;
                                Epoint = loop1 - spin * CGlobals::ON2_Npoles;
                                OND_Solver(
                                    b"contour\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    myid,
                                    numprocs,
                                    myid2,
                                    numprocs2,
                                    Nloop1,
                                    CGlobals::mpi_comm_level1,
                                    spin,
                                    Epoint,
                                    Real_Ene,
                                    Nmat,
                                    NZE,
                                    PZE,
                                    Depth_Level,
                                    Number_Division,
                                    Trial_ChemP,
                                    Hall,
                                    Sall,
                                    DMall,
                                    WRG,
                                    conv_index_row,
                                    conv_index_col,
                                    conv_ind2,
                                    TNZE,
                                );
                            }
                            loop1 += numprocs;
                        }
                    }
                }
            }
            if (0 as ::core::ffi::c_int) < measure_time {
                'port_c_scope_40242: {
                    dtime(&raw mut etime);
                    printf(
                        b"myid=%2d OND_Solver time2 =%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        myid,
                        etime - stime,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            if (0 as ::core::ffi::c_int) < measure_time {
                dtime(&raw mut stime);
            }
            eachsum = 0.0f64;
            'port_c_scope_35927: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_40182: {
                        'port_c_scope_40183: {
                            i = 0 as ::core::ffi::c_int;
                            while i < TNZE {
                                'port_c_scope_40187: {
                                    eachsum += *(*DMall.offset(spin as isize)).offset(i as isize)
                                        * *Sall.offset(i as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            MPI_Allreduce(
                &raw mut eachsum as *const ::core::ffi::c_void,
                &raw mut totalsum as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            if SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_40141: {
                    eachsum *= 2.0f64;
                    totalsum *= 2.0f64;
                }
            }
            if (0 as ::core::ffi::c_int) < measure_time {
                'port_c_scope_40110: {
                    dtime(&raw mut etime);
                    printf(
                        b"myid=%2d OND_Solver time3=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        myid,
                        etime - stime,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            x3 = Trial_ChemP;
            y3 = -TZ + totalsum + CGlobals::system_charge;
            pTrial_ChemP[3 as ::core::ffi::c_int as usize] = x3;
            pDiff_Num[3 as ::core::ffi::c_int as usize] = y3;
            if (0 as ::core::ffi::c_int) < measure_time {
                'port_c_scope_40043: {
                    printf(
                        b"myid=%2d eachsum=%15.12f totalsum=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        myid,
                        eachsum,
                        totalsum,
                    );
                    if myid == 0 as ::core::ffi::c_int {
                        printf(
                            b"SSS SCF_iter=%2d num_loop=%2d x3=%18.15f y3=%18.15f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            SCF_iter,
                            num_loop,
                            x3,
                            y3,
                        );
                    }
                }
            }
            if 0.01f64 < fabs(y3) && num_loop == 1 as ::core::ffi::c_int {
                'port_c_scope_35970: {
                    cTrial_ChemP = Trial_ChemP;
                    dE_step = 0.02f64 / eV2Hartree;
                    if 0.0f64 < y3 {
                        'port_c_scope_39989: {
                            startE = x3
                                - dE_step * CGlobals::ON2_Npoles as ::core::ffi::c_double * 0.8f64;
                        }
                    } else {
                        'port_c_scope_39990: {
                            startE = x3
                                - dE_step * CGlobals::ON2_Npoles as ::core::ffi::c_double * 0.2f64;
                        }
                    }
                    if Nloop1 <= numprocs {
                        'port_c_scope_39785: {
                            loop1 = myworld2B;
                            spin = loop1 / CGlobals::ON2_Npoles;
                            Epoint = loop1 - spin * CGlobals::ON2_Npoles;
                            Real_Ene = startE + dE_step * Epoint as ::core::ffi::c_double;
                            OND_Solver(
                                b"retarded\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                myid,
                                numprocs,
                                myid2,
                                numprocs2,
                                Nloop1,
                                *MPI_CommWD2B.offset(myworld2B as isize),
                                spin,
                                Epoint,
                                Real_Ene,
                                Nmat,
                                NZE,
                                PZE,
                                Depth_Level,
                                Number_Division,
                                Trial_ChemP,
                                Hall,
                                Sall,
                                DMall,
                                WRG,
                                conv_index_row,
                                conv_index_col,
                                conv_ind2,
                                TNZE,
                            );
                        }
                    } else {
                        'port_c_scope_39786: {
                            'port_c_scope_39787: {
                                loop1 = myid;
                                while loop1 < Nloop1 {
                                    'port_c_scope_39791: {
                                        spin = loop1 / CGlobals::ON2_Npoles;
                                        Epoint = loop1 - spin * CGlobals::ON2_Npoles;
                                        Real_Ene =
                                            startE + dE_step * Epoint as ::core::ffi::c_double;
                                        OND_Solver(
                                            b"retarded\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            myid,
                                            numprocs,
                                            myid2,
                                            numprocs2,
                                            Nloop1,
                                            CGlobals::mpi_comm_level1,
                                            spin,
                                            Epoint,
                                            Real_Ene,
                                            Nmat,
                                            NZE,
                                            PZE,
                                            Depth_Level,
                                            Number_Division,
                                            Trial_ChemP,
                                            Hall,
                                            Sall,
                                            DMall,
                                            WRG,
                                            conv_index_row,
                                            conv_index_col,
                                            conv_ind2,
                                            TNZE,
                                        );
                                    }
                                    loop1 += numprocs;
                                }
                            }
                        }
                    }
                    if 0.0f64 < y3 {
                        ChemP0 =
                            x3 - dE_step * CGlobals::ON2_Npoles as ::core::ffi::c_double * 0.8f64;
                    } else {
                        ChemP0 =
                            x3 + dE_step * CGlobals::ON2_Npoles as ::core::ffi::c_double * 0.8f64;
                    }
                    eachsum = 0.0f64;
                    'port_c_scope_39227: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_39645: {
                                'port_c_scope_39646: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::ON2_Npoles {
                                        'port_c_scope_39650: {
                                            Real_Ene =
                                                startE + dE_step * i as ::core::ffi::c_double;
                                            x = (Real_Ene - Trial_ChemP) * CGlobals::Beta;
                                            f0 = 1.0f64 / (1.0f64 + exp(x));
                                            x = (Real_Ene - ChemP0) * CGlobals::Beta;
                                            f1 = 1.0f64 / (1.0f64 + exp(x));
                                            eachsum += *(*WRG.offset(spin as isize))
                                                .offset(i as isize)
                                                * (f1 - f0);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    eachsum = eachsum / PI * dE_step;
                    if SpinP_switch == 0 as ::core::ffi::c_int {
                        eachsum *= 2.0f64;
                    }
                    MPI_Allreduce(
                        &raw mut eachsum as *const ::core::ffi::c_void,
                        &raw mut totalsum as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_DOUBLE,
                        MPI_SUM,
                        CGlobals::mpi_comm_level1,
                    );
                    if (1 as ::core::ffi::c_int) < measure_time {
                        'port_c_scope_39579: {
                            printf(
                                b"GGG1 SCF_iter=%2d Trial_ChemP=%15.12f ChemP0=%15.12f y3=%15.12f totalsum=%15.12f\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                SCF_iter,
                                Trial_ChemP,
                                ChemP0,
                                y3,
                                totalsum,
                            );
                        }
                    }
                    if 0.0f64 < y3 * (y3 + totalsum) {
                        'port_c_scope_39271: {
                            Trial_ChemP = ChemP0;
                        }
                    } else {
                        'port_c_scope_39272: {
                            if 0.0f64 < y3 {
                                'port_c_scope_39537: {
                                    ChemP_MAX = Trial_ChemP;
                                    ChemP_MIN = ChemP0;
                                }
                            } else {
                                'port_c_scope_39538: {
                                    ChemP_MAX = ChemP0;
                                    ChemP_MIN = Trial_ChemP;
                                }
                            }
                            loop {
                                'port_c_scope_39290: {
                                    ChemP0 = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                                    eachsum = 0.0f64;
                                    'port_c_scope_39298: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= SpinP_switch {
                                            'port_c_scope_39413: {
                                                'port_c_scope_39414: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::ON2_Npoles {
                                                        'port_c_scope_39418: {
                                                            Real_Ene = startE
                                                                + dE_step
                                                                    * i as ::core::ffi::c_double;
                                                            x = (Real_Ene - Trial_ChemP)
                                                                * CGlobals::Beta;
                                                            f0 = 1.0f64 / (1.0f64 + exp(x));
                                                            x = (Real_Ene - ChemP0)
                                                                * CGlobals::Beta;
                                                            f1 = 1.0f64 / (1.0f64 + exp(x));
                                                            eachsum += *(*WRG
                                                                .offset(spin as isize))
                                                            .offset(i as isize)
                                                                * (f1 - f0);
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            spin += 1;
                                        }
                                    }
                                    eachsum = eachsum / PI * dE_step;
                                    if SpinP_switch == 0 as ::core::ffi::c_int {
                                        eachsum *= 2.0f64;
                                    }
                                    MPI_Allreduce(
                                        &raw mut eachsum as *const ::core::ffi::c_void,
                                        &raw mut totalsum as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        MPI_DOUBLE,
                                        MPI_SUM,
                                        CGlobals::mpi_comm_level1,
                                    );
                                    if (1 as ::core::ffi::c_int) < measure_time {
                                        'port_c_scope_39343: {
                                            printf(
                                                b"EEE myid=%2d SCF_iter=%2d ChemP=%15.12f diff=%15.12f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                myid,
                                                SCF_iter,
                                                ChemP0,
                                                y3 + totalsum,
                                            );
                                        }
                                    }
                                    if 0.0f64 <= y3 + totalsum {
                                        'port_c_scope_39321: {
                                            ChemP_MAX = ChemP0;
                                        }
                                    } else {
                                        'port_c_scope_39322: {
                                            ChemP_MIN = ChemP0;
                                        }
                                    }
                                    if fabs(y3 + totalsum) < 1.0e-8f64 {
                                        po6 = 1 as ::core::ffi::c_int;
                                    }
                                }
                                if !(po6 == 0 as ::core::ffi::c_int) {
                                    break;
                                }
                            }
                            Trial_ChemP = cTrial_ChemP + 2.0f64 * (ChemP0 - cTrial_ChemP);
                        }
                    }
                    pTrial_ChemP[0 as ::core::ffi::c_int as usize] = x3;
                    pDiff_Num[0 as ::core::ffi::c_int as usize] = y3;
                    DeltaMu[6 as ::core::ffi::c_int as usize] = Trial_ChemP - cTrial_ChemP;
                    pDiff_Num[4 as ::core::ffi::c_int as usize] = y3;
                }
            } else {
                'port_c_scope_35971: {
                    Trial_ChemP = Find_Trial_ChemP_by_Muller(
                        SCF_iter,
                        num_loop,
                        &raw mut pTrial_ChemP as *mut ::core::ffi::c_double,
                        &raw mut pDiff_Num as *mut ::core::ffi::c_double,
                        &raw mut DeltaMu as *mut ::core::ffi::c_double,
                        &raw mut DeltaN as *mut ::core::ffi::c_double,
                        &raw mut DeltaNp as *mut ::core::ffi::c_double,
                    );
                }
            }
            if fabs(y3) < 1.0e-8f64 || fabs(y3) < 1.0e-7f64 && SCF_iter < 5 as ::core::ffi::c_int {
                'port_c_scope_35939: {
                    end_flag = 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_35940: {
                    num_loop += 1;
                }
            }
        }
        if !(end_flag == 0 as ::core::ffi::c_int && num_loop < 13 as ::core::ffi::c_int) {
            break;
        }
    }
    CGlobals::ChemP = Trial_ChemP;
    if myid == Host_ID {
        'port_c_scope_35887: {
            printf(
                b"<Cluster2>  SCF_iter=%2d ChemP_Iter=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                SCF_iter,
                num_loop,
            );
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_35046: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_35675: {
                MPI_Allreduce(
                    (*DMall.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *const ::core::ffi::c_void,
                    Sall.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    TNZE,
                    MPI_DOUBLE,
                    MPI_SUM,
                    CGlobals::mpi_comm_level1,
                );
                k = *is1.offset(myid as isize);
                'port_c_scope_35678: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_35682: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_35686: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_35690: {
                                        'port_c_scope_35691: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_35695: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    'port_c_scope_35699: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_35703: {
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *Sall.offset(k as isize);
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
            }
            spin += 1;
        }
    }
    My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
    My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
    'port_c_scope_35049: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_35481: {
                'port_c_scope_35482: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_35486: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_35490: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_35494: {
                                        wanB = *CGlobals::WhatSpecies.offset(
                                            *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(j as isize)
                                                as isize,
                                        );
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_35497: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < tnoA {
                                                'port_c_scope_35501: {
                                                    'port_c_scope_35502: {
                                                        l = 0 as ::core::ffi::c_int;
                                                        while l < tnoB {
                                                            'port_c_scope_35506: {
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_35051: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_35428: {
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
    if SpinP_switch == 0 as ::core::ffi::c_int {
        *Eele1.offset(1 as ::core::ffi::c_int as isize) =
            *Eele1.offset(0 as ::core::ffi::c_int as isize);
    }
    free_flag = 1 as ::core::ffi::c_int;
    Nested_Dissection(
        free_flag,
        Nmat,
        MP,
        &raw mut Depth_Level,
        &raw mut Number_Division,
    );
    free(is1 as *mut ::core::ffi::c_void);
    free(NZE as *mut ::core::ffi::c_void);
    free(PZE as *mut ::core::ffi::c_void);
    'port_c_scope_35058: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_35347: {
                free(*WRG.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(WRG as *mut ::core::ffi::c_void);
    'port_c_scope_35060: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmat {
            'port_c_scope_35315: {
                free(*conv_ind2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(conv_ind2 as *mut ::core::ffi::c_void);
    'port_c_scope_35062: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_35282: {
                free(*DMall.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(DMall as *mut ::core::ffi::c_void);
    'port_c_scope_35064: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_35248: {
                free(*Hall.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Hall as *mut ::core::ffi::c_void);
    free(Sall as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    free(conv_index_row as *mut ::core::ffi::c_void);
    free(conv_index_col as *mut ::core::ffi::c_void);
    if Num_Comm_World1 <= numprocs {
        'port_c_scope_35193: {
            MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
        }
    }
    free(NPROCS_ID1 as *mut ::core::ffi::c_void);
    free(Comm_World1 as *mut ::core::ffi::c_void);
    free(NPROCS_WD1 as *mut ::core::ffi::c_void);
    free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
    free(MPI_CommWD1 as *mut ::core::ffi::c_void);
    if Nloop1 <= numprocs {
        'port_c_scope_35099: {
            MPI_Comm_free(MPI_CommWD2B.offset(myworld2B as isize) as *mut MPI_Comm);
            free(NPROCS_ID2B as *mut ::core::ffi::c_void);
            free(Comm_World2B as *mut ::core::ffi::c_void);
            free(NPROCS_WD2B as *mut ::core::ffi::c_void);
            free(Comm_World_StartID2B as *mut ::core::ffi::c_void);
            free(MPI_CommWD2B as *mut ::core::ffi::c_void);
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
unsafe extern "C" fn Find_Trial_ChemP_by_Muller(
    mut SCF_iter: ::core::ffi::c_int,
    mut num_loop: ::core::ffi::c_int,
    mut pTrial_ChemP: *mut ::core::ffi::c_double,
    mut pDiff_Num: *mut ::core::ffi::c_double,
    mut DeltaMu: *mut ::core::ffi::c_double,
    mut DeltaN: *mut ::core::ffi::c_double,
    mut DeltaNp: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut stepw: ::core::ffi::c_double = 0.;
    let mut y31: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut x3: ::core::ffi::c_double = 0.;
    let mut y0: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut y3: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut num4: ::core::ffi::c_int = 0;
    let mut po3: ::core::ffi::c_int = 0;
    let mut po4: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut g0: ::core::ffi::c_double = 0.;
    let mut g1: ::core::ffi::c_double = 0.;
    let mut g2: ::core::ffi::c_double = 0.;
    let mut dFa: ::core::ffi::c_double = 0.;
    let mut dFb: ::core::ffi::c_double = 0.;
    let mut dFc: ::core::ffi::c_double = 0.;
    let mut dF: ::core::ffi::c_double = 0.;
    let mut dF0: ::core::ffi::c_double = 0.;
    let mut F: ::core::ffi::c_double = 0.;
    let mut xx: [::core::ffi::c_double; 5] = [0.; 5];
    let mut yy: [::core::ffi::c_double; 5] = [0.; 5];
    let mut zz: [::core::ffi::c_double; 5] = [0.; 5];
    let mut yy0: [::core::ffi::c_double; 5] = [0.; 5];
    let mut z0: ::core::ffi::c_double = 0.;
    let mut z1: ::core::ffi::c_double = 0.;
    let mut z2: ::core::ffi::c_double = 0.;
    let mut a1: ::core::ffi::c_double = 0.;
    let mut a2: ::core::ffi::c_double = 0.;
    let mut a3: ::core::ffi::c_double = 0.;
    let mut det: ::core::ffi::c_double = 0.;
    let mut a11: ::core::ffi::c_double = 0.;
    let mut a12: ::core::ffi::c_double = 0.;
    let mut a13: ::core::ffi::c_double = 0.;
    let mut a21: ::core::ffi::c_double = 0.;
    let mut a22: ::core::ffi::c_double = 0.;
    let mut a23: ::core::ffi::c_double = 0.;
    let mut a31: ::core::ffi::c_double = 0.;
    let mut a32: ::core::ffi::c_double = 0.;
    let mut a33: ::core::ffi::c_double = 0.;
    let mut scaling4: ::core::ffi::c_double = 0.;
    let mut Trial_ChemP: ::core::ffi::c_double = 0.;
    let mut Trial_ChemP0: ::core::ffi::c_double = 0.;
    let mut flag_nan: ::core::ffi::c_int = 0;
    let mut nanchar: [::core::ffi::c_char; 300] = [0; 300];
    Trial_ChemP = *pTrial_ChemP.offset(3 as ::core::ffi::c_int as isize);
    x0 = *pTrial_ChemP.offset(0 as ::core::ffi::c_int as isize);
    x1 = *pTrial_ChemP.offset(1 as ::core::ffi::c_int as isize);
    x2 = *pTrial_ChemP.offset(2 as ::core::ffi::c_int as isize);
    x3 = *pTrial_ChemP.offset(3 as ::core::ffi::c_int as isize);
    y0 = *pDiff_Num.offset(0 as ::core::ffi::c_int as isize);
    y1 = *pDiff_Num.offset(1 as ::core::ffi::c_int as isize);
    y2 = *pDiff_Num.offset(2 as ::core::ffi::c_int as isize);
    y3 = *pDiff_Num.offset(3 as ::core::ffi::c_int as isize);
    y31 = *pDiff_Num.offset(4 as ::core::ffi::c_int as isize);
    if num_loop == 2 as ::core::ffi::c_int {
        'port_c_scope_39053: {
            *DeltaMu.offset(2 as ::core::ffi::c_int as isize) =
                *DeltaMu.offset(1 as ::core::ffi::c_int as isize);
            *DeltaN.offset(2 as ::core::ffi::c_int as isize) =
                *DeltaN.offset(1 as ::core::ffi::c_int as isize);
            *DeltaNp.offset(2 as ::core::ffi::c_int as isize) =
                *DeltaNp.offset(1 as ::core::ffi::c_int as isize);
            *DeltaMu.offset(1 as ::core::ffi::c_int as isize) =
                *DeltaMu.offset(0 as ::core::ffi::c_int as isize);
            *DeltaN.offset(1 as ::core::ffi::c_int as isize) =
                *DeltaN.offset(0 as ::core::ffi::c_int as isize);
            *DeltaNp.offset(1 as ::core::ffi::c_int as isize) =
                *DeltaNp.offset(0 as ::core::ffi::c_int as isize);
            *DeltaMu.offset(0 as ::core::ffi::c_int as isize) =
                *DeltaMu.offset(6 as ::core::ffi::c_int as isize);
            *DeltaN.offset(0 as ::core::ffi::c_int as isize) = y31;
            *DeltaNp.offset(0 as ::core::ffi::c_int as isize) = y3;
        }
    }
    if num_loop == 1 as ::core::ffi::c_int {
        'port_c_scope_36131: {
            y31 = y3;
            if SCF_iter < 4 as ::core::ffi::c_int {
                'port_c_scope_38497: {
                    stepw = fabs(y3);
                    if 0.02f64 < stepw {
                        stepw = -sgn(y3) * 0.02f64;
                    } else {
                        stepw = -(y3 + 10.0f64 * y3 * y3);
                    }
                    Trial_ChemP = Trial_ChemP + stepw;
                }
            } else {
                'port_c_scope_38498: {
                    z0 = *DeltaNp.offset(0 as ::core::ffi::c_int as isize);
                    z1 = *DeltaNp.offset(1 as ::core::ffi::c_int as isize);
                    z2 = *DeltaNp.offset(2 as ::core::ffi::c_int as isize);
                    a11 = *DeltaN.offset(0 as ::core::ffi::c_int as isize);
                    a12 = *DeltaMu.offset(0 as ::core::ffi::c_int as isize);
                    a13 = *DeltaN.offset(0 as ::core::ffi::c_int as isize)
                        * *DeltaMu.offset(0 as ::core::ffi::c_int as isize);
                    a21 = *DeltaN.offset(1 as ::core::ffi::c_int as isize);
                    a22 = *DeltaMu.offset(1 as ::core::ffi::c_int as isize);
                    a23 = *DeltaN.offset(1 as ::core::ffi::c_int as isize)
                        * *DeltaMu.offset(1 as ::core::ffi::c_int as isize);
                    a31 = *DeltaN.offset(2 as ::core::ffi::c_int as isize);
                    a32 = *DeltaMu.offset(2 as ::core::ffi::c_int as isize);
                    a33 = *DeltaN.offset(2 as ::core::ffi::c_int as isize)
                        * *DeltaMu.offset(2 as ::core::ffi::c_int as isize);
                    det = a11 * a22 * a33 + a21 * a32 * a13 + a31 * a12 * a23
                        - a11 * a32 * a23
                        - a31 * a22 * a13
                        - a21 * a12 * a33;
                    a1 = ((a22 * a33 - a23 * a32) * z0
                        + (a13 * a32 - a12 * a33) * z1
                        + (a12 * a23 - a13 * a22) * z2)
                        / det;
                    a2 = ((a23 * a31 - a21 * a33) * z0
                        + (a11 * a33 - a13 * a31) * z1
                        + (a13 * a21 - a11 * a23) * z2)
                        / det;
                    a3 = ((a21 * a32 - a22 * a31) * z0
                        + (a12 * a31 - a11 * a32) * z1
                        + (a11 * a22 - a12 * a21) * z2)
                        / det;
                    stepw = -a1 * y3 / (a2 + a3 * y3);
                    flag_nan = 0 as ::core::ffi::c_int;
                    sprintf(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                        stepw,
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
                        'port_c_scope_38520: {
                            flag_nan = 1 as ::core::ffi::c_int;
                            stepw = fabs(y3);
                            if 0.02f64 < stepw {
                                stepw = -sgn(y3) * 0.02f64;
                            } else {
                                stepw = -(y3 + y3 * y3);
                            }
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    } else {
                        'port_c_scope_38521: {
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    }
                }
            }
            x0 = x3;
            y0 = y3;
        }
    } else if num_loop == 2 as ::core::ffi::c_int {
        'port_c_scope_36134: {
            x1 = x3;
            y1 = y3;
            Trial_ChemP0 = (x1 * y0 - x0 * y1) / (y0 - y1);
            if 0.1f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                'port_c_scope_38420: {
                    Trial_ChemP = Trial_ChemP + 0.1f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                }
            } else {
                'port_c_scope_38421: {
                    Trial_ChemP = Trial_ChemP0;
                }
            }
        }
    } else if num_loop == 3 as ::core::ffi::c_int {
        'port_c_scope_36137: {
            x2 = x3;
            y2 = y3;
            a = y0 / (x0 - x2) / (x0 - x1) - y1 / (x1 - x2) / (x0 - x1)
                + y2 / (x0 - x2) / (x1 - x2);
            b = -(x2 + x1) * y0 / (x0 - x2) / (x0 - x1) + (x0 + x2) * y1 / (x1 - x2) / (x0 - x1)
                - (x1 + x0) * y2 / (x0 - x2) / (x1 - x2);
            c = x1 * x2 * y0 / (x0 - x2) / (x0 - x1) - x2 * x0 * y1 / (x1 - x2) / (x0 - x1)
                + x0 * x1 * y2 / (x0 - x2) / (x1 - x2);
            po4 = 0 as ::core::ffi::c_int;
            num4 = 0 as ::core::ffi::c_int;
            scaling4 = 0.3f64;
            dF = 1000.0f64;
            loop {
                'port_c_scope_37951: {
                    g0 = a * x0 * x0 + b * x0 + c - y0;
                    g1 = a * x1 * x1 + b * x1 + c - y1;
                    g2 = a * x2 * x2 + b * x2 + c - y2;
                    dFa = 2.0f64 * (g0 * x0 * x0 + g1 * x1 * x1 + g2 * x2 * x2);
                    dFb = 2.0f64 * (g0 * x0 + g1 * x1 + g2 * x2);
                    dFc = 2.0f64 * (g0 + g1 + g2);
                    F = g0 * g0 + g1 * g1 + g2 * g2;
                    dF0 = dF;
                    dF = sqrt(fabs(dFa * dFa + dFb * dFb + dFc * dFc));
                    if dF0 < dF {
                        scaling4 /= 1.5f64;
                    }
                    a -= scaling4 * dFa;
                    b -= scaling4 * dFb;
                    c -= scaling4 * dFc;
                    if dF < 1.0e-11f64 {
                        po4 = 1 as ::core::ffi::c_int;
                    }
                    num4 += 1;
                }
                if !(po4 == 0 as ::core::ffi::c_int && num4 < 100 as ::core::ffi::c_int) {
                    break;
                }
            }
            if 0.0f64 <= b {
                Trial_ChemP0 = -2.0f64 * c
                    / (b + sqrt(fabs(
                        b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                    )));
            } else {
                Trial_ChemP0 =
                    (-b + sqrt(fabs(
                        b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                    ))) / (2.0f64 * a);
            }
            flag_nan = 0 as ::core::ffi::c_int;
            sprintf(
                &raw mut nanchar as *mut ::core::ffi::c_char,
                b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                Trial_ChemP0,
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
                'port_c_scope_37729: {
                    flag_nan = 1 as ::core::ffi::c_int;
                    stepw = fabs(y3);
                    if 0.02f64 < stepw {
                        stepw = -sgn(y3) * 0.02f64;
                    } else {
                        stepw = -(y3 + y3 * y3);
                    }
                    Trial_ChemP = Trial_ChemP + stepw;
                }
            } else {
                'port_c_scope_37730: {
                    if 0.02f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                        'port_c_scope_37733: {
                            Trial_ChemP = Trial_ChemP + 0.02f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                        }
                    } else {
                        'port_c_scope_37734: {
                            Trial_ChemP = Trial_ChemP0;
                        }
                    }
                }
            }
        }
    } else {
        'port_c_scope_36138: {
            Trial_ChemP0 = Trial_ChemP;
            xx[1 as ::core::ffi::c_int as usize] = x0;
            xx[2 as ::core::ffi::c_int as usize] = x1;
            xx[3 as ::core::ffi::c_int as usize] = x2;
            xx[4 as ::core::ffi::c_int as usize] = x3;
            yy[1 as ::core::ffi::c_int as usize] = y0;
            yy[2 as ::core::ffi::c_int as usize] = y1;
            yy[3 as ::core::ffi::c_int as usize] = y2;
            yy[4 as ::core::ffi::c_int as usize] = y3;
            qsort_double(
                4 as ::core::ffi::c_long,
                &raw mut xx as *mut ::core::ffi::c_double,
                &raw mut yy as *mut ::core::ffi::c_double,
            );
            po3 = 0 as ::core::ffi::c_int;
            'port_c_scope_36150: {
                i = 1 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_37605: {
                        if yy[i as usize] * yy[(i + 1 as ::core::ffi::c_int) as usize] < 0.0f64 {
                            'port_c_scope_37608: {
                                i0 = i;
                                po3 = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if po3 == 1 as ::core::ffi::c_int {
                'port_c_scope_36153: {
                    if i0 == 1 as ::core::ffi::c_int {
                        'port_c_scope_37292: {
                            x0 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                            x1 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                            x2 = xx[(i0 + 2 as ::core::ffi::c_int) as usize];
                            y0 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                            y1 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                            y2 = yy[(i0 + 2 as ::core::ffi::c_int) as usize];
                        }
                    } else if i0 == 2 as ::core::ffi::c_int {
                        'port_c_scope_37295: {
                            if fabs(yy[(i0 - 1 as ::core::ffi::c_int) as usize])
                                < fabs(yy[(i0 + 2 as ::core::ffi::c_int) as usize])
                            {
                                'port_c_scope_37370: {
                                    x0 = xx[(i0 - 1 as ::core::ffi::c_int) as usize];
                                    x1 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    x2 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                                    y0 = yy[(i0 - 1 as ::core::ffi::c_int) as usize];
                                    y1 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    y2 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                                }
                            } else {
                                'port_c_scope_37371: {
                                    x0 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    x1 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                                    x2 = xx[(i0 + 2 as ::core::ffi::c_int) as usize];
                                    y0 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    y1 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                                    y2 = yy[(i0 + 2 as ::core::ffi::c_int) as usize];
                                }
                            }
                        }
                    } else if i0 == 3 as ::core::ffi::c_int {
                        'port_c_scope_37298: {
                            x0 = xx[(i0 - 1 as ::core::ffi::c_int) as usize];
                            x1 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                            x2 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                            y0 = yy[(i0 - 1 as ::core::ffi::c_int) as usize];
                            y1 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                            y2 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                        }
                    }
                    a = y0 / (x0 - x2) / (x0 - x1) - y1 / (x1 - x2) / (x0 - x1)
                        + y2 / (x0 - x2) / (x1 - x2);
                    b = -(x2 + x1) * y0 / (x0 - x2) / (x0 - x1)
                        + (x0 + x2) * y1 / (x1 - x2) / (x0 - x1)
                        - (x1 + x0) * y2 / (x0 - x2) / (x1 - x2);
                    c = x1 * x2 * y0 / (x0 - x2) / (x0 - x1) - x2 * x0 * y1 / (x1 - x2) / (x0 - x1)
                        + x0 * x1 * y2 / (x0 - x2) / (x1 - x2);
                    po4 = 0 as ::core::ffi::c_int;
                    num4 = 0 as ::core::ffi::c_int;
                    scaling4 = 0.3f64;
                    dF = 1000.0f64;
                    loop {
                        'port_c_scope_36826: {
                            g0 = a * x0 * x0 + b * x0 + c - y0;
                            g1 = a * x1 * x1 + b * x1 + c - y1;
                            g2 = a * x2 * x2 + b * x2 + c - y2;
                            dFa = 2.0f64 * (g0 * x0 * x0 + g1 * x1 * x1 + g2 * x2 * x2);
                            dFb = 2.0f64 * (g0 * x0 + g1 * x1 + g2 * x2);
                            dFc = 2.0f64 * (g0 + g1 + g2);
                            F = g0 * g0 + g1 * g1 + g2 * g2;
                            dF0 = dF;
                            dF = sqrt(fabs(dFa * dFa + dFb * dFb + dFc * dFc));
                            if dF0 < dF {
                                scaling4 /= 1.5f64;
                            }
                            a -= scaling4 * dFa;
                            b -= scaling4 * dFb;
                            c -= scaling4 * dFc;
                            if dF < 1.0e-11f64 {
                                po4 = 1 as ::core::ffi::c_int;
                            }
                            num4 += 1;
                        }
                        if !(po4 == 0 as ::core::ffi::c_int && num4 < 100 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    if 0.0f64 <= b {
                        Trial_ChemP0 = -2.0f64 * c
                            / (b + sqrt(fabs(
                                b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                            )));
                    } else {
                        Trial_ChemP0 =
                            (-b + sqrt(fabs(
                                b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                            ))) / (2.0f64 * a);
                    }
                    flag_nan = 0 as ::core::ffi::c_int;
                    sprintf(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                        Trial_ChemP0,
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
                        'port_c_scope_36601: {
                            flag_nan = 1 as ::core::ffi::c_int;
                            stepw = fabs(y3);
                            if 0.02f64 < stepw {
                                stepw = -sgn(y3) * 0.02f64;
                            } else {
                                stepw = -(y3 + y3 * y3);
                            }
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    } else {
                        'port_c_scope_36602: {
                            if 0.02f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                                'port_c_scope_36605: {
                                    Trial_ChemP =
                                        Trial_ChemP + 0.02f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                                }
                            } else {
                                'port_c_scope_36606: {
                                    Trial_ChemP = Trial_ChemP0;
                                }
                            }
                        }
                    }
                }
            } else {
                'port_c_scope_36154: {
                    yy[1 as ::core::ffi::c_int as usize] = fabs(y0);
                    yy[2 as ::core::ffi::c_int as usize] = fabs(y1);
                    yy[3 as ::core::ffi::c_int as usize] = fabs(y2);
                    yy[4 as ::core::ffi::c_int as usize] = fabs(y3);
                    zz[1 as ::core::ffi::c_int as usize] =
                        1 as ::core::ffi::c_int as ::core::ffi::c_double;
                    zz[2 as ::core::ffi::c_int as usize] =
                        2 as ::core::ffi::c_int as ::core::ffi::c_double;
                    zz[3 as ::core::ffi::c_int as usize] =
                        3 as ::core::ffi::c_int as ::core::ffi::c_double;
                    zz[4 as ::core::ffi::c_int as usize] =
                        4 as ::core::ffi::c_int as ::core::ffi::c_double;
                    xx[1 as ::core::ffi::c_int as usize] = x0;
                    xx[2 as ::core::ffi::c_int as usize] = x1;
                    xx[3 as ::core::ffi::c_int as usize] = x2;
                    xx[4 as ::core::ffi::c_int as usize] = x3;
                    yy0[1 as ::core::ffi::c_int as usize] = y0;
                    yy0[2 as ::core::ffi::c_int as usize] = y1;
                    yy0[3 as ::core::ffi::c_int as usize] = y2;
                    yy0[4 as ::core::ffi::c_int as usize] = y3;
                    qsort_double(
                        4 as ::core::ffi::c_long,
                        &raw mut yy as *mut ::core::ffi::c_double,
                        &raw mut zz as *mut ::core::ffi::c_double,
                    );
                    i0 = zz[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
                    i1 = zz[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
                    i2 = zz[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
                    x0 = xx[i0 as usize];
                    x1 = xx[i1 as usize];
                    x2 = xx[i2 as usize];
                    y0 = yy0[i0 as usize];
                    y1 = yy0[i1 as usize];
                    y2 = yy0[i2 as usize];
                    Trial_ChemP0 = (x1 * y0 - x0 * y1) / (y0 - y1);
                    flag_nan = 0 as ::core::ffi::c_int;
                    sprintf(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                        Trial_ChemP0,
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
                        'port_c_scope_36186: {
                            flag_nan = 1 as ::core::ffi::c_int;
                            stepw = fabs(y3);
                            if 0.02f64 < stepw {
                                stepw = -sgn(y3) * 0.02f64;
                            } else {
                                stepw = -(y3 + y3 * y3);
                            }
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    } else {
                        'port_c_scope_36187: {
                            if 0.02f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                                'port_c_scope_36190: {
                                    Trial_ChemP =
                                        Trial_ChemP + 0.02f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                                }
                            } else {
                                'port_c_scope_36191: {
                                    Trial_ChemP = Trial_ChemP0;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    *pTrial_ChemP.offset(0 as ::core::ffi::c_int as isize) = x0;
    *pTrial_ChemP.offset(1 as ::core::ffi::c_int as isize) = x1;
    *pTrial_ChemP.offset(2 as ::core::ffi::c_int as isize) = x2;
    *pTrial_ChemP.offset(3 as ::core::ffi::c_int as isize) = x3;
    *pDiff_Num.offset(0 as ::core::ffi::c_int as isize) = y0;
    *pDiff_Num.offset(1 as ::core::ffi::c_int as isize) = y1;
    *pDiff_Num.offset(2 as ::core::ffi::c_int as isize) = y2;
    *pDiff_Num.offset(3 as ::core::ffi::c_int as isize) = y3;
    *pDiff_Num.offset(4 as ::core::ffi::c_int as isize) = y31;
    *DeltaMu.offset(6 as ::core::ffi::c_int as isize) = stepw;
    return Trial_ChemP;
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
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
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
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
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
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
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
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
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
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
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
        pub(super) static mut W: ::core::ffi::c_double;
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
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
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
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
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
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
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
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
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
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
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
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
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
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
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
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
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
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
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
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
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
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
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
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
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
    #[no_mangle]
    pub static mut Index_BC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut EindB: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut SindB: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut SindC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut EindC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut invp: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Cnum: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Bnum: [*mut *mut *mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
            2];
    #[no_mangle]
    pub static mut Anum: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Ci: *mut *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_int>()
            as *mut *mut *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Bi: [*mut *mut *mut *mut ::core::ffi::c_int; 2] =
        [::core::ptr::null::<*mut *mut *mut ::core::ffi::c_int>()
            as *mut *mut *mut *mut ::core::ffi::c_int; 2];
    #[no_mangle]
    pub static mut Ai: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Bx: [*mut *mut *mut *mut dcomplex; 2] =
        [::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex; 2];
    #[no_mangle]
    pub static mut Cx: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut IBx: [*mut *mut *mut *mut dcomplex; 2] =
        [::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex; 2];
    #[no_mangle]
    pub static mut ICx: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut Ax: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut IAx: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut IA0: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut IS: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut IA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Lvec: [*mut *mut *mut dcomplex; 2] =
        [::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex; 2];
    #[no_mangle]
    pub static mut Vvec2: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut Vvec: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut Q0: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut Q1: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut VvecTmp: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ISTmp: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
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
