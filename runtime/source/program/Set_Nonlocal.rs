// Original source: source/Set_Nonlocal.c.
// /**********************************************************************
//   Set_Nonlocal.c:
//
//      Set_Nonlocal.c is a subroutine to calculate matrix elements
//      and the derivatives of nonlocal potentials in the momentum space.
//
//   Log of Set_Nonlocal.c:
//
//      15/Sep/2002  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn RF_BesselF(
        Gensi: ::core::ffi::c_int,
        GL: ::core::ffi::c_int,
        Mul: ::core::ffi::c_int,
        R: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn dampingF(rcut: ::core::ffi::c_double, r: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn xyz2spherical(
        x: ::core::ffi::c_double,
        y: ::core::ffi::c_double,
        z: ::core::ffi::c_double,
        xo: ::core::ffi::c_double,
        yo: ::core::ffi::c_double,
        zo: ::core::ffi::c_double,
        S_coordinate: *mut ::core::ffi::c_double,
    );
    fn Spherical_Bessel(
        x: ::core::ffi::c_double,
        lmax: ::core::ffi::c_int,
        sb: *mut ::core::ffi::c_double,
        dsb: *mut ::core::ffi::c_double,
    );
    fn ComplexSH(
        l: ::core::ffi::c_int,
        m: ::core::ffi::c_int,
        theta: ::core::ffi::c_double,
        phi: ::core::ffi::c_double,
        SH: *mut ::core::ffi::c_double,
        dSHt: *mut ::core::ffi::c_double,
        dSHp: *mut ::core::ffi::c_double,
    );
    fn Gaunt(
        l: ::core::ffi::c_int,
        m: ::core::ffi::c_int,
        l1: ::core::ffi::c_int,
        m1: ::core::ffi::c_int,
        l2: ::core::ffi::c_int,
        m2: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    fn Cadd(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Cmul(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Conjg(z: dcomplex) -> dcomplex;
    fn CRmul(a: dcomplex, x: ::core::ffi::c_double) -> dcomplex;
    fn Im_pow(fu: ::core::ffi::c_int, Ls: ::core::ffi::c_int) -> dcomplex;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
pub const Radial_kmin: ::core::ffi::c_double = 10e-7f64;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
#[no_mangle]
pub unsafe extern "C" fn Set_Nonlocal(
    mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    dtime(&raw mut TStime);
    Nonlocal0(HNL, DS_NL);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn Nonlocal0(
    mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut so: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut jg0: ::core::ffi::c_int = 0;
    let mut Mj_AN0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut size_NLH: ::core::ffi::c_int = 0;
    let mut size_SumNL0: ::core::ffi::c_int = 0;
    let mut size_TmpNL: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut Snd_DS_NL_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Original_Mc_AN: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut rcutA: ::core::ffi::c_double = 0.;
    let mut rcutB: ::core::ffi::c_double = 0.;
    let mut rcut: ::core::ffi::c_double = 0.;
    let mut dmp: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut NLH: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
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
    let mut OneD_Nloop: ::core::ffi::c_int = 0;
    let mut OneD2Mc_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut OneD2h_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    size_SumNL0 = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int);
    size_TmpNL = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (2 as ::core::ffi::c_int
            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize]
        * (2 as ::core::ffi::c_int * CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize]
            + 1 as ::core::ffi::c_int);
    if firsttime != 0 {
        'port_c_scope_27380: {
            PrintMemory(
                b"Set_Nonlocal: SumNL0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumNL0 as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_Nonlocal: SumNLr0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumNL0 as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_Nonlocal: TmpNL\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_Nonlocal: TmpNLr\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_Nonlocal: TmpNLt\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_Nonlocal: TmpNLp\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_11181: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_27338: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_27340: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_27344: {
                            OneD_Nloop += 1;
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    OneD2Mc_AN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((OneD_Nloop + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    OneD2h_AN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((OneD_Nloop + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_11185: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_27248: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_27250: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_27254: {
                            *OneD2Mc_AN.offset(OneD_Nloop as isize) = Mc_AN;
                            *OneD2h_AN.offset(OneD_Nloop as isize) = h_AN;
                            OneD_Nloop += 1;
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if measure_time != 0 {
        dtime(&raw mut stime);
    }
    crate::port_openmp::parallel(&|| 'port_c_scope_11188: {
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Nloop: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut Rnh: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut so: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut l: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut LL: ::core::ffi::c_int = 0;
        let mut L0: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut L: ::core::ffi::c_int = 0;
        let mut Mul0: ::core::ffi::c_int = 0;
        let mut M0: ::core::ffi::c_int = 0;
        let mut M1: ::core::ffi::c_int = 0;
        let mut num0: ::core::ffi::c_int = 0;
        let mut num1: ::core::ffi::c_int = 0;
        let mut Lmax: ::core::ffi::c_int = 0;
        let mut Lmax_Four_Int: ::core::ffi::c_int = 0;
        let mut Ls: ::core::ffi::c_int = 0;
        let mut dx: ::core::ffi::c_double = 0.;
        let mut dy: ::core::ffi::c_double = 0.;
        let mut dz: ::core::ffi::c_double = 0.;
        let mut r: ::core::ffi::c_double = 0.;
        let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
        let mut siT: ::core::ffi::c_double = 0.;
        let mut coT: ::core::ffi::c_double = 0.;
        let mut siP: ::core::ffi::c_double = 0.;
        let mut coP: ::core::ffi::c_double = 0.;
        let mut gant: ::core::ffi::c_double = 0.;
        let mut theta: ::core::ffi::c_double = 0.;
        let mut phi: ::core::ffi::c_double = 0.;
        let mut SH: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHt: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHp: [::core::ffi::c_double; 2] = [0.; 2];
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut Normk: ::core::ffi::c_double = 0.;
        let mut kmin: ::core::ffi::c_double = 0.;
        let mut kmax: ::core::ffi::c_double = 0.;
        let mut Bessel_Pro0: ::core::ffi::c_double = 0.;
        let mut Bessel_Pro1: ::core::ffi::c_double = 0.;
        let mut h: ::core::ffi::c_double = 0.;
        let mut coe0: ::core::ffi::c_double = 0.;
        let mut sj: ::core::ffi::c_double = 0.;
        let mut sjp: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp2: ::core::ffi::c_double = 0.;
        let mut tmp3: ::core::ffi::c_double = 0.;
        let mut tmp4: ::core::ffi::c_double = 0.;
        let mut SphB: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut SphBp: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut tmp_SphB: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut tmp_SphBp: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut SumNL0: *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
        let mut SumNLr0: *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
        let mut CsumNL0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumNLr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumNLt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumNLp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Cpow: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut TmpNL: *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
        let mut TmpNLr: *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
        let mut TmpNLt: *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
        let mut TmpNLp: *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut dcomplex>();
        let mut CmatNL0: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatNLr: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatNLt: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatNLp: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        TmpNL = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_20738: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_27032: {
                    let fresh0 = &raw mut *TmpNL.offset(i as isize);
                    *fresh0 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_27034: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_27038: {
                                let fresh1 =
                                    &raw mut *(*TmpNL.offset(i as isize)).offset(j as isize);
                                *fresh1 = malloc(
                                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut dcomplex;
                                'port_c_scope_27040: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_27044: {
                                            let fresh2 = &raw mut *(*(*TmpNL.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh2 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::List_YOUSO
                                                            [19 as ::core::ffi::c_int as usize]
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_27046: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_27050: {
                                                        let fresh3 = &raw mut *(*(*(*TmpNL
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh3 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[30
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut dcomplex;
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
                i += 1;
            }
        }
        TmpNLr = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_20740: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26828: {
                    let fresh4 = &raw mut *TmpNLr.offset(i as isize);
                    *fresh4 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_26830: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_26834: {
                                let fresh5 =
                                    &raw mut *(*TmpNLr.offset(i as isize)).offset(j as isize);
                                *fresh5 = malloc(
                                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut dcomplex;
                                'port_c_scope_26836: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_26840: {
                                            let fresh6 = &raw mut *(*(*TmpNLr.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh6 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::List_YOUSO
                                                            [19 as ::core::ffi::c_int as usize]
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_26842: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_26846: {
                                                        let fresh7 = &raw mut *(*(*(*TmpNLr
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh7 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[30
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut dcomplex;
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
                i += 1;
            }
        }
        TmpNLt = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_20742: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26624: {
                    let fresh8 = &raw mut *TmpNLt.offset(i as isize);
                    *fresh8 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_26626: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_26630: {
                                let fresh9 =
                                    &raw mut *(*TmpNLt.offset(i as isize)).offset(j as isize);
                                *fresh9 = malloc(
                                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut dcomplex;
                                'port_c_scope_26632: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_26636: {
                                            let fresh10 = &raw mut *(*(*TmpNLt.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh10 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::List_YOUSO
                                                            [19 as ::core::ffi::c_int as usize]
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_26638: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_26642: {
                                                        let fresh11 = &raw mut *(*(*(*TmpNLt
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh11 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[30
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut dcomplex;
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
                i += 1;
            }
        }
        TmpNLp = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_20744: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26420: {
                    let fresh12 = &raw mut *TmpNLp.offset(i as isize);
                    *fresh12 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_26422: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_26426: {
                                let fresh13 =
                                    &raw mut *(*TmpNLp.offset(i as isize)).offset(j as isize);
                                *fresh13 = malloc(
                                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut dcomplex;
                                'port_c_scope_26428: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_26432: {
                                            let fresh14 = &raw mut *(*(*TmpNLp.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh14 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::List_YOUSO
                                                            [19 as ::core::ffi::c_int as usize]
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_26434: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_26438: {
                                                        let fresh15 = &raw mut *(*(*(*TmpNLp
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh15 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[30
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut dcomplex;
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
                i += 1;
            }
        }
        SumNL0 = malloc(
            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut ::core::ffi::c_double;
        'port_c_scope_20746: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26324: {
                    let fresh16 = &raw mut *SumNL0.offset(i as isize);
                    *fresh16 = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_26326: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_26330: {
                                let fresh17 =
                                    &raw mut *(*SumNL0.offset(i as isize)).offset(j as isize);
                                *fresh17 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (CGlobals::List_YOUSO
                                                [19 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        SumNLr0 = malloc(
            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut ::core::ffi::c_double;
        'port_c_scope_20748: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26228: {
                    let fresh18 = &raw mut *SumNLr0.offset(i as isize);
                    *fresh18 = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_26230: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_26234: {
                                let fresh19 =
                                    &raw mut *(*SumNLr0.offset(i as isize)).offset(j as isize);
                                *fresh19 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (CGlobals::List_YOUSO
                                                [19 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        CmatNL0 = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_20750: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26159: {
                    let fresh20 = &raw mut *CmatNL0.offset(i as isize);
                    *fresh20 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatNLr = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_20752: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26090: {
                    let fresh21 = &raw mut *CmatNLr.offset(i as isize);
                    *fresh21 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatNLt = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_20754: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_26021: {
                    let fresh22 = &raw mut *CmatNLt.offset(i as isize);
                    *fresh22 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatNLp = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_20756: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_25952: {
                    let fresh23 = &raw mut *CmatNLp.offset(i as isize);
                    *fresh23 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_20760: {
            Nloop = OMPID * OneD_Nloop / Nthrds;
            while Nloop < (OMPID + 1 as ::core::ffi::c_int) * OneD_Nloop / Nthrds {
                'port_c_scope_21682: {
                    dtime(&raw mut Stime_atom);
                    Mc_AN = *OneD2Mc_AN.offset(Nloop as isize);
                    h_AN = *OneD2h_AN.offset(Nloop as isize);
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                    Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                    dx = *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        + *(*CGlobals::atv.offset(Rnh as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                    dy = *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        + *(*CGlobals::atv.offset(Rnh as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                    dz = *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                        + *(*CGlobals::atv.offset(Rnh as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                    xyz2spherical(
                        dx,
                        dy,
                        dz,
                        0.0f64,
                        0.0f64,
                        0.0f64,
                        &raw mut S_coordinate as *mut ::core::ffi::c_double,
                    );
                    r = S_coordinate[0 as ::core::ffi::c_int as usize];
                    theta = S_coordinate[1 as ::core::ffi::c_int as usize];
                    phi = S_coordinate[2 as ::core::ffi::c_int as usize];
                    if r < 1.0e-10f64 {
                        r = 1.0e-10f64;
                    }
                    siT = sin(theta);
                    coT = cos(theta);
                    siP = sin(phi);
                    coP = cos(phi);
                    'port_c_scope_21703: {
                        so = 0 as ::core::ffi::c_int;
                        while so <= *CGlobals::VPS_j_dependency.offset(Hwan as isize) {
                            'port_c_scope_21728: {
                                kmin = Radial_kmin;
                                kmax = CGlobals::PAO_Nkmax;
                                'port_c_scope_21731: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                                        'port_c_scope_25416: {
                                            'port_c_scope_25417: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(Cwan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_25421: {
                                                        'port_c_scope_25422: {
                                                            L = 1 as ::core::ffi::c_int;
                                                            while L
                                                                <= *CGlobals::Spe_Num_RVPS
                                                                    .offset(Hwan as isize)
                                                            {
                                                                'port_c_scope_25426: {
                                                                    L1 = *(*CGlobals::Spe_VPS_List
                                                                        .offset(Hwan as isize))
                                                                    .offset(L as isize);
                                                                    'port_c_scope_25428: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_25432: {
                                                                                'port_c_scope_25433: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_25437: {
                                                                                            *(*(*(*(*TmpNL.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*TmpNLr.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*TmpNLt.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*TmpNLp.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                        }
                                                                                        M1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            M0 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                L += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        L0 += 1;
                                    }
                                }
                                Lmax = -(10 as ::core::ffi::c_int);
                                'port_c_scope_21733: {
                                    L = 1 as ::core::ffi::c_int;
                                    while L <= *CGlobals::Spe_Num_RVPS.offset(Hwan as isize) {
                                        'port_c_scope_25369: {
                                            if Lmax
                                                < *(*CGlobals::Spe_VPS_List.offset(Hwan as isize))
                                                    .offset(L as isize)
                                            {
                                                Lmax = *(*CGlobals::Spe_VPS_List
                                                    .offset(Hwan as isize))
                                                .offset(L as isize);
                                            }
                                        }
                                        L += 1;
                                    }
                                }
                                if *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) < Lmax {
                                    Lmax_Four_Int = 2 as ::core::ffi::c_int * Lmax;
                                } else {
                                    Lmax_Four_Int = 2 as ::core::ffi::c_int
                                        * *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize);
                                }
                                SphB = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_21736: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                                        'port_c_scope_25293: {
                                            let fresh24 = &raw mut *SphB.offset(LL as isize);
                                            *fresh24 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::OneD_Grid
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                        }
                                        LL += 1;
                                    }
                                }
                                SphBp = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_21738: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                                        'port_c_scope_25245: {
                                            let fresh25 = &raw mut *SphBp.offset(LL as isize);
                                            *fresh25 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::OneD_Grid
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                        }
                                        LL += 1;
                                    }
                                }
                                tmp_SphB = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                tmp_SphBp = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                h = (kmax - kmin) / CGlobals::OneD_Grid as ::core::ffi::c_double;
                                'port_c_scope_21742: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i <= CGlobals::OneD_Grid {
                                        'port_c_scope_25111: {
                                            Normk = kmin + i as ::core::ffi::c_double * h;
                                            Spherical_Bessel(
                                                Normk * r,
                                                Lmax_Four_Int,
                                                tmp_SphB,
                                                tmp_SphBp,
                                            );
                                            'port_c_scope_25114: {
                                                LL = 0 as ::core::ffi::c_int;
                                                while LL <= Lmax_Four_Int {
                                                    'port_c_scope_25118: {
                                                        *(*SphB.offset(LL as isize))
                                                            .offset(i as isize) =
                                                            *tmp_SphB.offset(LL as isize);
                                                        *(*SphBp.offset(LL as isize))
                                                            .offset(i as isize) =
                                                            *tmp_SphBp.offset(LL as isize);
                                                    }
                                                    LL += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                free(tmp_SphBp as *mut ::core::ffi::c_void);
                                free(tmp_SphB as *mut ::core::ffi::c_void);
                                'port_c_scope_21745: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL <= Lmax_Four_Int {
                                        'port_c_scope_23205: {
                                            'port_c_scope_23206: {
                                                L0 = 0 as ::core::ffi::c_int;
                                                while L0
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_25003: {
                                                        'port_c_scope_25004: {
                                                            Mul0 = 0 as ::core::ffi::c_int;
                                                            while Mul0
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_25008: {
                                                                    'port_c_scope_25009: {
                                                                        L = 1 as ::core::ffi::c_int;
                                                                        while L
                                                                            <= *CGlobals::Spe_Num_RVPS.offset(
                                                                                Hwan as isize,
                                                                            )
                                                                        {
                                                                            'port_c_scope_25013: {
                                                                                *(*(*SumNL0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L as isize) = 0.0f64;
                                                                                *(*(*SumNLr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L as isize) = 0.0f64;
                                                                            }
                                                                            L += 1;
                                                                        }
                                                                    }
                                                                }
                                                                Mul0 += 1;
                                                            }
                                                        }
                                                    }
                                                    L0 += 1;
                                                }
                                            }
                                            h = (kmax - kmin)
                                                / CGlobals::OneD_Grid as ::core::ffi::c_double;
                                            'port_c_scope_23208: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i <= CGlobals::OneD_Grid {
                                                    'port_c_scope_24018: {
                                                        if i == 0 as ::core::ffi::c_int
                                                            || i == CGlobals::OneD_Grid
                                                        {
                                                            coe0 = 0.50f64;
                                                        } else {
                                                            coe0 = 1.00f64;
                                                        }
                                                        Normk =
                                                            kmin + i as ::core::ffi::c_double * h;
                                                        sj = *(*SphB.offset(LL as isize))
                                                            .offset(i as isize);
                                                        sjp = *(*SphBp.offset(LL as isize))
                                                            .offset(i as isize);
                                                        'port_c_scope_24023: {
                                                            L0 = 0 as ::core::ffi::c_int;
                                                            while L0
                                                                <= *CGlobals::Spe_MaxL_Basis
                                                                    .offset(Cwan as isize)
                                                            {
                                                                'port_c_scope_24027: {
                                                                    'port_c_scope_24028: {
                                                                        Mul0 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while Mul0
                                                                            < *(*CGlobals::Spe_Num_Basis
                                                                                .offset(
                                                                                    Cwan as isize,
                                                                                ))
                                                                            .offset(L0 as isize)
                                                                        {
                                                                            'port_c_scope_24032: {
                                                                                Bessel_Pro0 =
                                                                                    RF_BesselF(
                                                                                        Cwan, L0,
                                                                                        Mul0,
                                                                                        Normk,
                                                                                    );
                                                                                tmp0 = coe0
                                                                                    * h
                                                                                    * Normk
                                                                                    * Normk
                                                                                    * Bessel_Pro0;
                                                                                tmp1 = tmp0 * sj;
                                                                                tmp2 = tmp0
                                                                                    * Normk
                                                                                    * sjp;
                                                                                'port_c_scope_24037: {
                                                                                    L = 1 as ::core::ffi::c_int;
                                                                                    while L <= *CGlobals::Spe_Num_RVPS.offset(Hwan as isize) {
                                                                                        'port_c_scope_24041: {
                                                                                            Bessel_Pro1 = NLRF_BesselF(Hwan, L, so, Normk);
                                                                                            tmp3 = tmp1 * Bessel_Pro1;
                                                                                            tmp4 = tmp2 * Bessel_Pro1;
                                                                                            *(*(*SumNL0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset(L as isize) += tmp3;
                                                                                            *(*(*SumNLr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset(L as isize) += tmp4;
                                                                                        }
                                                                                        L += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            Mul0 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                L0 += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            if h_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_23940: {
                                                    'port_c_scope_23941: {
                                                        L0 = 0 as ::core::ffi::c_int;
                                                        while L0
                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                .offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_23945: {
                                                                'port_c_scope_23946: {
                                                                    Mul0 = 0 as ::core::ffi::c_int;
                                                                    while Mul0
                                                                        < *(*CGlobals::Spe_Num_Basis.offset(
                                                                            Cwan as isize,
                                                                        ))
                                                                        .offset(L0 as isize)
                                                                    {
                                                                        'port_c_scope_23950: {
                                                                            'port_c_scope_23951: {
                                                                                L = 1 as ::core::ffi::c_int;
                                                                                while L <= *CGlobals::Spe_Num_RVPS.offset(Hwan as isize) {
                                                                                    'port_c_scope_23955: {
                                                                                        *(*(*SumNLr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                            .offset(L as isize) = 0.0f64;
                                                                                    }
                                                                                    L += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        Mul0 += 1;
                                                                    }
                                                                }
                                                            }
                                                            L0 += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            'port_c_scope_23210: {
                                                m = -LL;
                                                while m <= LL {
                                                    'port_c_scope_23214: {
                                                        ComplexSH(
                                                            LL,
                                                            m,
                                                            theta,
                                                            phi,
                                                            &raw mut SH
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut dSHt
                                                                as *mut ::core::ffi::c_double,
                                                            &raw mut dSHp
                                                                as *mut ::core::ffi::c_double,
                                                        );
                                                        SH[1 as ::core::ffi::c_int as usize] =
                                                            -SH[1 as ::core::ffi::c_int as usize];
                                                        dSHt[1 as ::core::ffi::c_int as usize] =
                                                            -dSHt[1 as ::core::ffi::c_int as usize];
                                                        dSHp[1 as ::core::ffi::c_int as usize] =
                                                            -dSHp[1 as ::core::ffi::c_int as usize];
                                                        CY = Complex(
                                                            SH[0 as ::core::ffi::c_int as usize],
                                                            SH[1 as ::core::ffi::c_int as usize],
                                                        );
                                                        CYt = Complex(
                                                            dSHt[0 as ::core::ffi::c_int as usize],
                                                            dSHt[1 as ::core::ffi::c_int as usize],
                                                        );
                                                        CYp = Complex(
                                                            dSHp[0 as ::core::ffi::c_int as usize],
                                                            dSHp[1 as ::core::ffi::c_int as usize],
                                                        );
                                                        'port_c_scope_23222: {
                                                            L0 = 0 as ::core::ffi::c_int;
                                                            while L0
                                                                <= *CGlobals::Spe_MaxL_Basis
                                                                    .offset(Cwan as isize)
                                                            {
                                                                'port_c_scope_23226: {
                                                                    'port_c_scope_23227: {
                                                                        Mul0 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while Mul0
                                                                            < *(*CGlobals::Spe_Num_Basis
                                                                                .offset(
                                                                                    Cwan as isize,
                                                                                ))
                                                                            .offset(L0 as isize)
                                                                        {
                                                                            'port_c_scope_23231: {
                                                                                'port_c_scope_23232: {
                                                                                    L = 1 as ::core::ffi::c_int;
                                                                                    while L <= *CGlobals::Spe_Num_RVPS.offset(Hwan as isize) {
                                                                                        'port_c_scope_23236: {
                                                                                            L1 = *(*CGlobals::Spe_VPS_List.offset(Hwan as isize))
                                                                                                .offset(L as isize);
                                                                                            Ls = -L0 + L1 + LL;
                                                                                            if abs(L1 - LL) <= L0 && L0 <= L1 + LL {
                                                                                                'port_c_scope_23241: {
                                                                                                    Cpow = Im_pow(-(1 as ::core::ffi::c_int), Ls);
                                                                                                    CY1 = Cmul(Cpow, CY);
                                                                                                    CYt1 = Cmul(Cpow, CYt);
                                                                                                    CYp1 = Cmul(Cpow, CYp);
                                                                                                    'port_c_scope_23246: {
                                                                                                        M0 = -L0;
                                                                                                        while M0 <= L0 {
                                                                                                            'port_c_scope_23250: {
                                                                                                                M1 = M0 - m;
                                                                                                                if abs(M1) <= L1 {
                                                                                                                    'port_c_scope_23254: {
                                                                                                                        gant = Gaunt(L0, M0, L1, M1, LL, m);
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*SumNL0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L as isize);
                                                                                                                        Ctmp2 = CRmul(CY1, tmp0);
                                                                                                                        *(*(*(*(*TmpNL.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*TmpNL.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*SumNLr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L as isize);
                                                                                                                        Ctmp2 = CRmul(CY1, tmp0);
                                                                                                                        *(*(*(*(*TmpNLr.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*TmpNLr.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*SumNL0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L as isize);
                                                                                                                        Ctmp2 = CRmul(CYt1, tmp0);
                                                                                                                        *(*(*(*(*TmpNLt.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*TmpNLt.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*SumNL0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L as isize);
                                                                                                                        Ctmp2 = CRmul(CYp1, tmp0);
                                                                                                                        *(*(*(*(*TmpNLp.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*TmpNLp.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            M0 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        L += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            Mul0 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                L0 += 1;
                                                            }
                                                        }
                                                    }
                                                    m += 1;
                                                }
                                            }
                                        }
                                        LL += 1;
                                    }
                                }
                                'port_c_scope_21746: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                                        'port_c_scope_23179: {
                                            free(*SphB.offset(LL as isize)
                                                as *mut ::core::ffi::c_void);
                                        }
                                        LL += 1;
                                    }
                                }
                                free(SphB as *mut ::core::ffi::c_void);
                                'port_c_scope_21748: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                                        'port_c_scope_23144: {
                                            free(*SphBp.offset(LL as isize)
                                                as *mut ::core::ffi::c_void);
                                        }
                                        LL += 1;
                                    }
                                }
                                free(SphBp as *mut ::core::ffi::c_void);
                                num0 = 0 as ::core::ffi::c_int;
                                'port_c_scope_21751: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                                        'port_c_scope_21755: {
                                            'port_c_scope_21756: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(Cwan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_21760: {
                                                        num1 = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_21762: {
                                                            L = 1 as ::core::ffi::c_int;
                                                            while L
                                                                <= *CGlobals::Spe_Num_RVPS
                                                                    .offset(Hwan as isize)
                                                            {
                                                                'port_c_scope_21780: {
                                                                    L1 = *(*CGlobals::Spe_VPS_List
                                                                        .offset(Hwan as isize))
                                                                    .offset(L as isize);
                                                                    'port_c_scope_21782: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_22686: {
                                                                                'port_c_scope_22687: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_22691: {
                                                                                            CsumNL0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumNLr = Complex(0.0f64, 0.0f64);
                                                                                            CsumNLt = Complex(0.0f64, 0.0f64);
                                                                                            CsumNLp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_22696: {
                                                                                                k = -L0;
                                                                                                while k <= L0 {
                                                                                                    'port_c_scope_22776: {
                                                                                                        Ctmp1 = Conjg(
                                                                                                            CGlobals::Comp2Real[L0
                                                                                                                as usize][(L0 + M0) as usize][(L0 + k) as usize],
                                                                                                        );
                                                                                                        Ctmp0 = *(*(*(*(*TmpNL.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumNL0 = Cadd(CsumNL0, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*TmpNLr.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumNLr = Cadd(CsumNLr, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*TmpNLt.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumNLt = Cadd(CsumNLt, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*TmpNLp.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumNLp = Cadd(CsumNLp, Ctmp2);
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            *(*CmatNL0.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumNL0;
                                                                                            *(*CmatNLr.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumNLr;
                                                                                            *(*CmatNLt.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumNLt;
                                                                                            *(*CmatNLp.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumNLp;
                                                                                        }
                                                                                        M1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            M0 += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_21783: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_21801: {
                                                                                'port_c_scope_21802: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_21806: {
                                                                                            CsumNL0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumNLr = Complex(0.0f64, 0.0f64);
                                                                                            CsumNLt = Complex(0.0f64, 0.0f64);
                                                                                            CsumNLp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_21811: {
                                                                                                k = -L1;
                                                                                                while k <= L1 {
                                                                                                    'port_c_scope_22404: {
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatNL0.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumNL0 = Cadd(CsumNL0, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatNLr.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumNLr = Cadd(CsumNLr, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatNLt.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumNLt = Cadd(CsumNLt, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatNLp.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumNLp = Cadd(CsumNLp, Ctmp1);
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 8.0f64 * CsumNL0.r;
                                                                                            if h_AN != 0 as ::core::ffi::c_int {
                                                                                                'port_c_scope_21815: {
                                                                                                    if fabs(siT) < 10e-14f64 {
                                                                                                        'port_c_scope_21941: {
                                                                                                            *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumNLr.r + coT * coP / r * CsumNLt.r);
                                                                                                            *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumNLr.r + coT * siP / r * CsumNLt.r);
                                                                                                            *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                                .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumNLr.r - siT / r * CsumNLt.r);
                                                                                                        }
                                                                                                    } else {
                                                                                                        'port_c_scope_21942: {
                                                                                                            *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumNLr.r + coT * coP / r * CsumNLt.r
                                                                                                                    - siP / siT / r * CsumNLp.r);
                                                                                                            *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumNLr.r + coT * siP / r * CsumNLt.r
                                                                                                                    + coP / siT / r * CsumNLp.r);
                                                                                                            *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                                .offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumNLr.r - siT / r * CsumNLt.r);
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            } else {
                                                                                                'port_c_scope_21816: {
                                                                                                    *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        M1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            M0 += 1;
                                                                        }
                                                                    }
                                                                    num1 = num1
                                                                        + 2 as ::core::ffi::c_int
                                                                            * L1
                                                                        + 1 as ::core::ffi::c_int;
                                                                }
                                                                L += 1;
                                                            }
                                                        }
                                                        num0 = num0
                                                            + 2 as ::core::ffi::c_int * L0
                                                            + 1 as ::core::ffi::c_int;
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        L0 += 1;
                                    }
                                }
                            }
                            so += 1;
                        }
                    }
                    dtime(&raw mut Etime_atom);
                    crate::port_openmp::port_critical(|| {
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    });
                }
                Nloop += 1;
            }
        }
        'port_c_scope_20761: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21648: {
                    free(*CmatNLp.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNLp as *mut ::core::ffi::c_void);
        'port_c_scope_20763: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21607: {
                    free(*CmatNLt.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNLt as *mut ::core::ffi::c_void);
        'port_c_scope_20765: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21566: {
                    free(*CmatNLr.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNLr as *mut ::core::ffi::c_void);
        'port_c_scope_20767: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21525: {
                    free(*CmatNL0.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNL0 as *mut ::core::ffi::c_void);
        'port_c_scope_20769: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21458: {
                    'port_c_scope_21459: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_21474: {
                                free(*(*SumNLr0.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*SumNLr0.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(SumNLr0 as *mut ::core::ffi::c_void);
        'port_c_scope_20771: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21391: {
                    'port_c_scope_21392: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_21407: {
                                free(*(*SumNL0.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*SumNL0.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(SumNL0 as *mut ::core::ffi::c_void);
        'port_c_scope_20773: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21242: {
                    'port_c_scope_21243: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_21258: {
                                'port_c_scope_21259: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_21278: {
                                            'port_c_scope_21279: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_21302: {
                                                        free(
                                                            *(*(*(*TmpNLp.offset(i as isize))
                                                                .offset(j as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            free(
                                                *(*(*TmpNLp.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpNLp.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpNLp.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpNLp as *mut ::core::ffi::c_void);
        'port_c_scope_20775: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_21093: {
                    'port_c_scope_21094: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_21109: {
                                'port_c_scope_21110: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_21129: {
                                            'port_c_scope_21130: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_21153: {
                                                        free(
                                                            *(*(*(*TmpNLt.offset(i as isize))
                                                                .offset(j as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            free(
                                                *(*(*TmpNLt.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpNLt.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpNLt.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpNLt as *mut ::core::ffi::c_void);
        'port_c_scope_20777: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_20944: {
                    'port_c_scope_20945: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_20960: {
                                'port_c_scope_20961: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_20980: {
                                            'port_c_scope_20981: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_21004: {
                                                        free(
                                                            *(*(*(*TmpNLr.offset(i as isize))
                                                                .offset(j as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            free(
                                                *(*(*TmpNLr.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpNLr.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpNLr.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpNLr as *mut ::core::ffi::c_void);
        'port_c_scope_20779: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_20791: {
                    'port_c_scope_20792: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_20808: {
                                'port_c_scope_20809: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_20829: {
                                            'port_c_scope_20830: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_20854: {
                                                        free(
                                                            *(*(*(*TmpNL.offset(i as isize))
                                                                .offset(j as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            free(
                                                *(*(*TmpNL.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpNL.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpNL.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpNL as *mut ::core::ffi::c_void);

        crate::port_openmp_next::flush();
    });
    if measure_time != 0 {
        'port_c_scope_20692: {
            dtime(&raw mut etime);
            time1 = etime - stime;
        }
    }

    MPI_Barrier(CGlobals::mpi_comm_level1);

    if measure_time != 0 {
        dtime(&raw mut stime);
    }
    NLH = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_11193: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_20603: {
                let fresh26 = &raw mut *NLH.offset(k as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut dcomplex;
                'port_c_scope_20605: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_20609: {
                            let fresh27 = &raw mut *(*NLH.offset(k as isize)).offset(i as isize);
                            *fresh27 =
                                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                        as size_t,
                                )) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    Snd_DS_NL_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_DS_NL_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_11196: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_20553: {
                *CGlobals::F_Snd_Num_WK.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *CGlobals::F_Rcv_Num_WK.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    loop {
        'port_c_scope_18876: {
            'port_c_scope_18882: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_20247: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_20337: {
                                size1 = 0 as ::core::ffi::c_int;
                                n = *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                Mc_AN =
                                    *(*CGlobals::Snd_MAN.offset(IDS as isize)).offset(n as isize);
                                Gc_AN =
                                    *(*CGlobals::Snd_GAN.offset(IDS as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_20353: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_20389: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 =
                                                *CGlobals::Spe_Total_VPS_Pro.offset(Hwan as isize);
                                            size1 += (*CGlobals::VPS_j_dependency
                                                .offset(Hwan as isize)
                                                + 1 as ::core::ffi::c_int)
                                                * tno1
                                                * tno2;
                                        }
                                        h_AN += 1;
                                    }
                                }
                                *Snd_DS_NL_Size.offset(IDS as isize) = size1;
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
                            'port_c_scope_20338: {
                                *Snd_DS_NL_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize)
                        {
                            'port_c_scope_20278: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_DS_NL_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_20279: {
                                *Rcv_DS_NL_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                    ID += 1;
                }
            }
            'port_c_scope_18883: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_19005: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_19960: {
                                size1 = *Snd_DS_NL_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                n = *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                Mc_AN =
                                    *(*CGlobals::Snd_MAN.offset(IDS as isize)).offset(n as isize);
                                Gc_AN =
                                    *(*CGlobals::Snd_GAN.offset(IDS as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_19969: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_20002: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 =
                                                *CGlobals::Spe_Total_VPS_Pro.offset(Hwan as isize);
                                            'port_c_scope_20006: {
                                                so = 0 as ::core::ffi::c_int;
                                                while so
                                                    <= *CGlobals::VPS_j_dependency
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_20010: {
                                                        'port_c_scope_20011: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_20015: {
                                                                    'port_c_scope_20016: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_20020: {
                                                                                *tmp_array.offset(num as isize) = *(*(*(*(*(*DS_NL
                                                                                    .offset(so as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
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
                                                    so += 1;
                                                }
                                            }
                                        }
                                        h_AN += 1;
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
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize)
                        {
                            'port_c_scope_19055: {
                                size2 = *Rcv_DS_NL_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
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
                                n = *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                Original_Mc_AN = *CGlobals::F_TopMAN.offset(IDR as isize) + n;
                                Gc_AN =
                                    *(*CGlobals::Rcv_GAN.offset(IDR as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_19065: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_19711: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 =
                                                *CGlobals::Spe_Total_VPS_Pro.offset(Hwan as isize);
                                            'port_c_scope_19715: {
                                                so = 0 as ::core::ffi::c_int;
                                                while so
                                                    <= *CGlobals::VPS_j_dependency
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_19719: {
                                                        'port_c_scope_19720: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_19724: {
                                                                    'port_c_scope_19725: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_19729: {
                                                                                *(*(*(*(*(*DS_NL.offset(so as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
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
                                                    so += 1;
                                                }
                                            }
                                        }
                                        h_AN += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                                'port_c_scope_19067: {
                                    Mc_AN = 1 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_19078: {
                                            dtime(&raw mut Stime_atom);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                            rcutA = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                                            n = *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                            jg = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            'port_c_scope_19086: {
                                                j0 = 0 as ::core::ffi::c_int;
                                                while j0 <= fan {
                                                    'port_c_scope_19111: {
                                                        jg0 = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(j0 as isize);
                                                        Mj_AN0 =
                                                            *CGlobals::F_G2M.offset(jg0 as isize);
                                                        po = 0 as ::core::ffi::c_int;
                                                        if Original_Mc_AN == Mj_AN0 {
                                                            'port_c_scope_19586: {
                                                                po = 1 as ::core::ffi::c_int;
                                                                j = j0;
                                                            }
                                                        }
                                                        if po == 1 as ::core::ffi::c_int {
                                                            'port_c_scope_19118: {
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(jg as isize);
                                                                rcutB = *CGlobals::Spe_Atom_Cut1
                                                                    .offset(Hwan as isize);
                                                                rcut = rcutA + rcutB;
                                                                'port_c_scope_19122: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m
                                                                        < *CGlobals::Spe_Total_NO
                                                                            .offset(Cwan as isize)
                                                                    {
                                                                        'port_c_scope_19428: {
                                                                            'port_c_scope_19429: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                                                                    'port_c_scope_19433: {
                                                                                        (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .r = 0.0f64;
                                                                                        (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .r = 0.0f64;
                                                                                        (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .r = 0.0f64;
                                                                                        (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .i = 0.0f64;
                                                                                        (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .i = 0.0f64;
                                                                                        (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .i = 0.0f64;
                                                                                    }
                                                                                    n += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                                'port_c_scope_19123: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k <= fan {
                                                                        'port_c_scope_19345: {
                                                                            kg = *(*CGlobals::natn
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                            .offset(k as isize);
                                                                            wakg = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    kg as isize,
                                                                                );
                                                                            kl = *(*(*CGlobals::RMI1
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize);
                                                                            if 0 as ::core::ffi::c_int <= kl {
                                                                                'port_c_scope_19351: {
                                                                                    Multiply_DS_NL(
                                                                                        Mc_AN,
                                                                                        CGlobals::Matomnum + 1 as ::core::ffi::c_int,
                                                                                        k,
                                                                                        kl,
                                                                                        Cwan,
                                                                                        Hwan,
                                                                                        wakg,
                                                                                        NLH,
                                                                                    );
                                                                                }
                                                                            }
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                                dmp = dampingF(
                                                                    rcut,
                                                                    *(*CGlobals::Dis
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(j as isize),
                                                                );
                                                                'port_c_scope_19125: {
                                                                    p = 0 as ::core::ffi::c_int;
                                                                    while p < CGlobals::List_YOUSO[5
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                    {
                                                                        'port_c_scope_19129: {
                                                                            'port_c_scope_19130: {
                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                while i1 < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                                                                    'port_c_scope_19134: {
                                                                                        'port_c_scope_19135: {
                                                                                            j1 = 0 as ::core::ffi::c_int;
                                                                                            while j1 < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                                                                                'port_c_scope_19139: {
                                                                                                    *(*(*(*(*HNL.offset(p as isize)).offset(Mc_AN as isize))
                                                                                                        .offset(j as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(j1 as isize) = dmp
                                                                                                        * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                                            .offset(j1 as isize))
                                                                                                            .r * CGlobals::F_NL_flag as ::core::ffi::c_double;
                                                                                                    if CGlobals::SO_switch == 1 as ::core::ffi::c_int {
                                                                                                        'port_c_scope_19143: {
                                                                                                            *(*(*(*(*CGlobals::iHNL.offset(p as isize)).offset(Mc_AN as isize))
                                                                                                                .offset(j as isize))
                                                                                                                .offset(i1 as isize))
                                                                                                                .offset(j1 as isize) = dmp
                                                                                                                * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                                                    .offset(j1 as isize))
                                                                                                                    .i * CGlobals::F_NL_flag as ::core::ffi::c_double;
                                                                                                            *(*(*(*(*CGlobals::iHNL0.offset(p as isize)).offset(Mc_AN as isize))
                                                                                                                .offset(j as isize))
                                                                                                                .offset(i1 as isize))
                                                                                                                .offset(j1 as isize) = dmp
                                                                                                                * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                                                    .offset(j1 as isize))
                                                                                                                    .i * CGlobals::F_NL_flag as ::core::ffi::c_double;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                j1 += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    i1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        p += 1;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    j0 += 1;
                                                }
                                            }
                                            dtime(&raw mut Etime_atom);
                                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                Etime_atom - Stime_atom;
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                let fresh28 = &raw mut *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                *fresh28 += 1;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_19012: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                                free(tmp_array as *mut ::core::ffi::c_void);
                                let fresh29 = &raw mut *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                *fresh29 += 1;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            po = 0 as ::core::ffi::c_int;
            'port_c_scope_18885: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18889: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            po += *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize)
                        {
                            po += *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                        }
                    }
                    ID += 1;
                }
            }
        }
        if !(po != 0 as ::core::ffi::c_int) {
            break;
        }
    }
    free(Rcv_DS_NL_Size as *mut ::core::ffi::c_void);
    free(Snd_DS_NL_Size as *mut ::core::ffi::c_void);
    'port_c_scope_11200: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_18810: {
                'port_c_scope_18811: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_18827: {
                            free(*(*NLH.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*NLH.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(NLH as *mut ::core::ffi::c_void);
    if measure_time != 0 {
        'port_c_scope_18785: {
            dtime(&raw mut etime);
            time2 = etime - stime;
        }
    }

    MPI_Barrier(CGlobals::mpi_comm_level1);
    if measure_time != 0 {
        dtime(&raw mut stime);
    }
    crate::port_openmp::parallel(&|| 'port_c_scope_11205: {
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Nloop: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut fan: ::core::ffi::c_int = 0;
        let mut jg: ::core::ffi::c_int = 0;
        let mut i1: ::core::ffi::c_int = 0;
        let mut j1: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut Mj_AN: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut kg: ::core::ffi::c_int = 0;
        let mut wakg: ::core::ffi::c_int = 0;
        let mut kl: ::core::ffi::c_int = 0;
        let mut p: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        let mut L: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut L2: ::core::ffi::c_int = 0;
        let mut L3: ::core::ffi::c_int = 0;
        let mut rcutA: ::core::ffi::c_double = 0.;
        let mut rcutB: ::core::ffi::c_double = 0.;
        let mut rcut: ::core::ffi::c_double = 0.;
        let mut sum: ::core::ffi::c_double = 0.;
        let mut ene: ::core::ffi::c_double = 0.;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut ene_m: ::core::ffi::c_double = 0.;
        let mut ene_p: ::core::ffi::c_double = 0.;
        let mut dmp: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp2: ::core::ffi::c_double = 0.;
        let mut tmp3: ::core::ffi::c_double = 0.;
        let mut tmp4: ::core::ffi::c_double = 0.;
        let mut tmp5: ::core::ffi::c_double = 0.;
        let mut tmp6: ::core::ffi::c_double = 0.;
        let mut PFp: ::core::ffi::c_double = 0.;
        let mut PFm: ::core::ffi::c_double = 0.;
        let mut NLH: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
        let mut sum0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut sum1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut sum2: dcomplex = dcomplex { r: 0., i: 0. };
        NLH = malloc(
            (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
        ) as *mut *mut *mut dcomplex;
        'port_c_scope_11285: {
            k = 0 as ::core::ffi::c_int;
            while k < 3 as ::core::ffi::c_int {
                'port_c_scope_18675: {
                    let fresh30 = &raw mut *NLH.offset(k as isize);
                    *fresh30 = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_18677: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                            'port_c_scope_18681: {
                                let fresh31 =
                                    &raw mut *(*NLH.offset(k as isize)).offset(i as isize);
                                *fresh31 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                }
                k += 1;
            }
        }
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_11289: {
            Nloop = OMPID * OneD_Nloop / Nthrds;
            while Nloop < (OMPID + 1 as ::core::ffi::c_int) * OneD_Nloop / Nthrds {
                'port_c_scope_11357: {
                    dtime(&raw mut Stime_atom);
                    Mc_AN = *OneD2Mc_AN.offset(Nloop as isize);
                    j = *OneD2h_AN.offset(Nloop as isize);
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                    rcutA = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                    jg = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(j as isize);
                    Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                    if Mj_AN <= CGlobals::Matomnum {
                        'port_c_scope_11391: {
                            Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                            rcutB = *CGlobals::Spe_Atom_Cut1.offset(Hwan as isize);
                            rcut = rcutA + rcutB;
                            'port_c_scope_11395: {
                                m = 0 as ::core::ffi::c_int;
                                while m < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                    'port_c_scope_18391: {
                                        'port_c_scope_18392: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize)
                                            {
                                                'port_c_scope_18396: {
                                                    (*(*(*NLH.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .r = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .r = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .r = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .i = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .i = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .i = 0.0f64;
                                                }
                                                n += 1;
                                            }
                                        }
                                    }
                                    m += 1;
                                }
                            }
                            'port_c_scope_11396: {
                                k = 0 as ::core::ffi::c_int;
                                while k <= fan {
                                    'port_c_scope_11619: {
                                        kg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(k as isize);
                                        wakg = *CGlobals::WhatSpecies.offset(kg as isize);
                                        kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        if 0 as ::core::ffi::c_int <= kl {
                                            'port_c_scope_11625: {
                                                Multiply_DS_NL(
                                                    Mc_AN, Mj_AN, k, kl, Cwan, Hwan, wakg, NLH,
                                                );
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            dmp = dampingF(
                                rcut,
                                *(*CGlobals::Dis.offset(Gc_AN as isize)).offset(j as isize),
                            );
                            'port_c_scope_11398: {
                                p = 0 as ::core::ffi::c_int;
                                while p < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_11402: {
                                        'port_c_scope_11403: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1 < *CGlobals::Spe_Total_NO.offset(Cwan as isize)
                                            {
                                                'port_c_scope_11407: {
                                                    'port_c_scope_11408: {
                                                        j1 = 0 as ::core::ffi::c_int;
                                                        while j1
                                                            < *CGlobals::Spe_Total_NO
                                                                .offset(Hwan as isize)
                                                        {
                                                            'port_c_scope_11412: {
                                                                *(*(*(*(*HNL
                                                                    .offset(p as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize) =
                                                                    dmp * (*(*(*NLH
                                                                        .offset(p as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .r * CGlobals::F_NL_flag
                                                                        as ::core::ffi::c_double;
                                                                if CGlobals::SO_switch
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_11416: {
                                                                        *(*(*(*(*CGlobals::iHNL.offset(p as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset(j1 as isize) = dmp
                                                                            * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                .offset(j1 as isize))
                                                                                .i * CGlobals::F_NL_flag as ::core::ffi::c_double;
                                                                        *(*(*(*(*CGlobals::iHNL0.offset(p as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset(j1 as isize) = dmp
                                                                            * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                .offset(j1 as isize))
                                                                                .i * CGlobals::F_NL_flag as ::core::ffi::c_double;
                                                                    }
                                                                }
                                                            }
                                                            j1 += 1;
                                                        }
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                        }
                    }
                    dtime(&raw mut Etime_atom);
                    crate::port_openmp::port_critical(|| {
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    });
                }
                Nloop += 1;
            }
        }
        'port_c_scope_11290: {
            k = 0 as ::core::ffi::c_int;
            while k < 3 as ::core::ffi::c_int {
                'port_c_scope_11302: {
                    'port_c_scope_11303: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                            'port_c_scope_11319: {
                                free(*(*NLH.offset(k as isize)).offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(*NLH.offset(k as isize) as *mut ::core::ffi::c_void);
                }
                k += 1;
            }
        }
        free(NLH as *mut ::core::ffi::c_void);

        crate::port_openmp::port_barrier();
        crate::port_openmp_next::flush();
    });

    free(OneD2Mc_AN as *mut ::core::ffi::c_void);
    free(OneD2h_AN as *mut ::core::ffi::c_void);
    if measure_time != 0 {
        'port_c_scope_11241: {
            dtime(&raw mut etime);
            time3 = etime - stime;
        }
    }
    if measure_time != 0 {
        'port_c_scope_11218: {
            printf(
                b"Set_Nonlocal: myid=%2d time1=%10.5f time2=%10.5f time3=%10.5f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                time1,
                time2,
                time3,
            );
        }
    }

    MPI_Barrier(CGlobals::mpi_comm_level1);
}
#[no_mangle]
pub unsafe extern "C" fn Multiply_DS_NL(
    mut Mc_AN: ::core::ffi::c_int,
    mut Mj_AN: ::core::ffi::c_int,
    mut k: ::core::ffi::c_int,
    mut kl: ::core::ffi::c_int,
    mut Cwan: ::core::ffi::c_int,
    mut Hwan: ::core::ffi::c_int,
    mut wakg: ::core::ffi::c_int,
    mut NLH: *mut *mut *mut dcomplex,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut L1: ::core::ffi::c_int = 0;
    let mut L2: ::core::ffi::c_int = 0;
    let mut L3: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut target_spin: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut ene_core_hole: [[::core::ffi::c_double; 20]; 2] = [[0.; 20]; 2];
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumMul: [::core::ffi::c_double; 2] = [0.; 2];
    let mut ene: ::core::ffi::c_double = 0.;
    let mut PFp: ::core::ffi::c_double = 0.;
    let mut PFm: ::core::ffi::c_double = 0.;
    let mut ene_p: ::core::ffi::c_double = 0.;
    let mut ene_m: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut tmp5: ::core::ffi::c_double = 0.;
    let mut tmp6: ::core::ffi::c_double = 0.;
    let mut sum0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum2: dcomplex = dcomplex { r: 0., i: 0. };
    if *CGlobals::VPS_j_dependency.offset(wakg as isize) == 0 as ::core::ffi::c_int {
        'port_c_scope_11670: {
            'port_c_scope_18125: {
                m = 0 as ::core::ffi::c_int;
                while m < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                    'port_c_scope_18129: {
                        'port_c_scope_18130: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                'port_c_scope_18134: {
                                    sum = 0.0f64;
                                    L = 0 as ::core::ffi::c_int;
                                    'port_c_scope_18137: {
                                        L1 = 1 as ::core::ffi::c_int;
                                        while L1 <= *CGlobals::Spe_Num_RVPS.offset(wakg as isize) {
                                            'port_c_scope_18176: {
                                                ene = *(*(*CGlobals::Spe_VNLE
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(wakg as isize))
                                                .offset((L1 - 1 as ::core::ffi::c_int) as isize);
                                                L2 = 2 as ::core::ffi::c_int
                                                    * *(*CGlobals::Spe_VPS_List
                                                        .offset(wakg as isize))
                                                    .offset(L1 as isize);
                                                'port_c_scope_18179: {
                                                    L3 = 0 as ::core::ffi::c_int;
                                                    while L3 <= L2 {
                                                        'port_c_scope_18183: {
                                                            sum += ene
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(L as isize)
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(L as isize);
                                                            L += 1;
                                                        }
                                                        L3 += 1;
                                                    }
                                                }
                                            }
                                            L1 += 1;
                                        }
                                    }
                                    (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum;
                                    (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum;
                                }
                                n += 1;
                            }
                        }
                    }
                    m += 1;
                }
            }
        }
    } else if *CGlobals::VPS_j_dependency.offset(wakg as isize) == 1 as ::core::ffi::c_int {
        'port_c_scope_11673: {
            'port_c_scope_11674: {
                m = 0 as ::core::ffi::c_int;
                while m < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                    'port_c_scope_11678: {
                        'port_c_scope_11679: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                'port_c_scope_11683: {
                                    sum0 = Complex(0.0f64, 0.0f64);
                                    sum1 = Complex(0.0f64, 0.0f64);
                                    sum2 = Complex(0.0f64, 0.0f64);
                                    L = 0 as ::core::ffi::c_int;
                                    'port_c_scope_11688: {
                                        L1 = 1 as ::core::ffi::c_int;
                                        while L1 <= *CGlobals::Spe_Num_RVPS.offset(wakg as isize) {
                                            'port_c_scope_11805: {
                                                ene_p = *(*(*CGlobals::Spe_VNLE
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(wakg as isize))
                                                .offset((L1 - 1 as ::core::ffi::c_int) as isize);
                                                ene_m = *(*(*CGlobals::Spe_VNLE
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(wakg as isize))
                                                .offset((L1 - 1 as ::core::ffi::c_int) as isize);
                                                if *(*CGlobals::Spe_VPS_List.offset(wakg as isize))
                                                    .offset(L1 as isize)
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17903: {
                                                        L2 = 0 as ::core::ffi::c_int;
                                                        PFp = 1.0f64;
                                                        PFm = 0.0f64;
                                                    }
                                                } else if *(*CGlobals::Spe_VPS_List
                                                    .offset(wakg as isize))
                                                .offset(L1 as isize)
                                                    == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17906: {
                                                        L2 = 2 as ::core::ffi::c_int;
                                                        PFp = 2.0f64 / 3.0f64;
                                                        PFm = 1.0f64 / 3.0f64;
                                                    }
                                                } else if *(*CGlobals::Spe_VPS_List
                                                    .offset(wakg as isize))
                                                .offset(L1 as isize)
                                                    == 2 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17909: {
                                                        L2 = 4 as ::core::ffi::c_int;
                                                        PFp = 3.0f64 / 5.0f64;
                                                        PFm = 2.0f64 / 5.0f64;
                                                    }
                                                } else if *(*CGlobals::Spe_VPS_List
                                                    .offset(wakg as isize))
                                                .offset(L1 as isize)
                                                    == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17912: {
                                                        L2 = 6 as ::core::ffi::c_int;
                                                        PFp = 4.0f64 / 7.0f64;
                                                        PFm = 3.0f64 / 7.0f64;
                                                    }
                                                }
                                                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13627: {
                                                        if L2 == 2 as ::core::ffi::c_int {
                                                            'port_c_scope_13630: {
                                                                sum2.r
                                                                    += ene_p / 3.0f64
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        - ene_p / 3.0f64
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize);
                                                                sum2.i
                                                                    += -ene_p / 3.0f64
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        + ene_p / 3.0f64
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                sum2.r
                                                                    -= ene_m / 3.0f64
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        - ene_m / 3.0f64
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize);
                                                                sum2.i
                                                                    -= -ene_m / 3.0f64
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        + ene_m / 3.0f64
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                            }
                                                        } else if L2 == 4 as ::core::ffi::c_int {
                                                            'port_c_scope_13633: {
                                                                tmp0 = sqrt(3.0f64);
                                                                tmp1 = ene_p / 5.0f64;
                                                                tmp2 = tmp0 * tmp1;
                                                                sum2.r
                                                                    += -tmp2
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp2
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                sum2.i
                                                                    += tmp2
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp2
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                tmp1 = ene_m / 5.0f64;
                                                                tmp2 = tmp0 * tmp1;
                                                                sum2.r
                                                                    -= -tmp2
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp2
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                sum2.i
                                                                    -= tmp2
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp2
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        - tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp1
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                            }
                                                        } else if L2 == 6 as ::core::ffi::c_int {
                                                            'port_c_scope_13636: {
                                                                tmp0 = sqrt(6.0f64);
                                                                tmp1 = sqrt(3.0f64 / 2.0f64);
                                                                tmp2 = sqrt(5.0f64 / 2.0f64);
                                                                tmp3 = ene_p / 7.0f64;
                                                                tmp4 = tmp1 * tmp3;
                                                                tmp5 = tmp2 * tmp3;
                                                                tmp6 = tmp0 * tmp3;
                                                                sum2.r
                                                                    += -tmp6
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        + tmp6
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                sum2.i
                                                                    += tmp6
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        - tmp6
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                tmp3 = ene_m / 7.0f64;
                                                                tmp4 = tmp1 * tmp3;
                                                                tmp5 = tmp2 * tmp3;
                                                                tmp6 = tmp0 * tmp3;
                                                                sum2.r
                                                                    -= -tmp6
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        + tmp6
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                sum2.i
                                                                    -= tmp6
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(k as isize))
                                                                            .offset(m as isize))
                                                                            .offset(L as isize)
                                                                        * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mj_AN as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(n as isize))
                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        - tmp6
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset(L as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                        - tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        + tmp5
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                        - tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                        + tmp4
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(m as isize))
                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                            * *(*(*(*(*(*CGlobals::DS_NL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(kl as isize))
                                                                                .offset(n as isize))
                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                            }
                                                        }
                                                    }
                                                }
                                                if L2 == 2 as ::core::ffi::c_int {
                                                    'port_c_scope_12071: {
                                                        tmp0 = ene_p / 3.0f64
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(k as isize))
                                                            .offset(m as isize))
                                                            .offset(L as isize)
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mj_AN as isize))
                                                            .offset(kl as isize))
                                                            .offset(n as isize))
                                                            .offset(
                                                                (L + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            - ene_p / 3.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(L as isize);
                                                        sum0.i += -tmp0;
                                                        sum1.i += tmp0;
                                                        tmp0 = ene_m / 3.0f64
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(k as isize))
                                                            .offset(m as isize))
                                                            .offset(L as isize)
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mj_AN as isize))
                                                            .offset(kl as isize))
                                                            .offset(n as isize))
                                                            .offset(
                                                                (L + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            - ene_m / 3.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(L as isize);
                                                        sum0.i += tmp0;
                                                        sum1.i += -tmp0;
                                                    }
                                                } else if L2 == 4 as ::core::ffi::c_int {
                                                    'port_c_scope_12074: {
                                                        tmp0 = ene_p * 2.0f64 / 5.0f64
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(k as isize))
                                                            .offset(m as isize))
                                                            .offset(
                                                                (L + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mj_AN as isize))
                                                            .offset(kl as isize))
                                                            .offset(n as isize))
                                                            .offset(
                                                                (L + 2 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            - ene_p * 2.0f64 / 5.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            + ene_p * 1.0f64 / 5.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            - ene_p * 1.0f64 / 5.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                );
                                                        sum0.i += -tmp0;
                                                        sum1.i += tmp0;
                                                        tmp0 = ene_m * 2.0f64 / 5.0f64
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(k as isize))
                                                            .offset(m as isize))
                                                            .offset(
                                                                (L + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mj_AN as isize))
                                                            .offset(kl as isize))
                                                            .offset(n as isize))
                                                            .offset(
                                                                (L + 2 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            - ene_m * 2.0f64 / 5.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            + ene_m * 1.0f64 / 5.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            - ene_m * 1.0f64 / 5.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                );
                                                        sum0.i += tmp0;
                                                        sum1.i += -tmp0;
                                                    }
                                                } else if L2 == 6 as ::core::ffi::c_int {
                                                    'port_c_scope_12077: {
                                                        tmp0 = ene_p * 1.0f64 / 7.0f64
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(k as isize))
                                                            .offset(m as isize))
                                                            .offset(
                                                                (L + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mj_AN as isize))
                                                            .offset(kl as isize))
                                                            .offset(n as isize))
                                                            .offset(
                                                                (L + 2 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            - ene_p * 1.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            + ene_p * 2.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            - ene_p * 2.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            + ene_p * 3.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 5 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 6 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            - ene_p * 3.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 6 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 5 as ::core::ffi::c_int)
                                                                        as isize,
                                                                );
                                                        sum0.i += -tmp0;
                                                        sum1.i += tmp0;
                                                        tmp0 = ene_m * 1.0f64 / 7.0f64
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(k as isize))
                                                            .offset(m as isize))
                                                            .offset(
                                                                (L + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            * *(*(*(*(*(*CGlobals::DS_NL
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mj_AN as isize))
                                                            .offset(kl as isize))
                                                            .offset(n as isize))
                                                            .offset(
                                                                (L + 2 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                            - ene_m * 1.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            + ene_m * 2.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            - ene_m * 2.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 4 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            + ene_m * 3.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 5 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 6 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            - ene_m * 3.0f64 / 7.0f64
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(
                                                                    (L + 6 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(
                                                                    (L + 5 as ::core::ffi::c_int)
                                                                        as isize,
                                                                );
                                                        sum0.i += tmp0;
                                                        sum1.i += -tmp0;
                                                    }
                                                }
                                                'port_c_scope_11811: {
                                                    L3 = 0 as ::core::ffi::c_int;
                                                    while L3 <= L2 {
                                                        'port_c_scope_11815: {
                                                            sum0.r += PFp
                                                                * ene_p
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(L as isize)
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(L as isize);
                                                            sum1.r += PFp
                                                                * ene_p
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(L as isize)
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(L as isize);
                                                            sum0.r += PFm
                                                                * ene_m
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(L as isize)
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(L as isize);
                                                            sum1.r += PFm
                                                                * ene_m
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(L as isize)
                                                                * *(*(*(*(*(*CGlobals::DS_NL
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(L as isize);
                                                            L += 1;
                                                        }
                                                        L3 += 1;
                                                    }
                                                }
                                            }
                                            L1 += 1;
                                        }
                                    }
                                    (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum0.r;
                                    (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum1.r;
                                    (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum2.r;
                                    (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .i += sum0.i;
                                    (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .i += sum1.i;
                                    (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .i += sum2.i;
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
#[no_mangle]
pub unsafe extern "C" fn NLRF_BesselF(
    mut Gensi: ::core::ffi::c_int,
    mut L: ::core::ffi::c_int,
    mut so: ::core::ffi::c_int,
    mut R: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut mp_min: ::core::ffi::c_int = 0;
    let mut mp_max: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut h1: ::core::ffi::c_double = 0.;
    let mut h2: ::core::ffi::c_double = 0.;
    let mut h3: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut f2: ::core::ffi::c_double = 0.;
    let mut f3: ::core::ffi::c_double = 0.;
    let mut f4: ::core::ffi::c_double = 0.;
    let mut g1: ::core::ffi::c_double = 0.;
    let mut g2: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut f: ::core::ffi::c_double = 0.;
    let mut result: ::core::ffi::c_double = 0.;
    mp_min = 0 as ::core::ffi::c_int;
    mp_max = CGlobals::Ngrid_NormK - 1 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    if R < *CGlobals::NormK.offset(0 as ::core::ffi::c_int as isize) {
        'port_c_scope_24742: {
            m = 1 as ::core::ffi::c_int;
        }
    } else if *CGlobals::NormK.offset(mp_max as isize) < R {
        'port_c_scope_24745: {
            result = 0.0f64;
            po = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_24746: {
            loop {
                'port_c_scope_24754: {
                    m = (mp_min + mp_max) / 2 as ::core::ffi::c_int;
                    if *CGlobals::NormK.offset(m as isize) < R {
                        mp_min = m;
                    } else {
                        mp_max = m;
                    }
                }
                if !(mp_max - mp_min != 1 as ::core::ffi::c_int) {
                    break;
                }
            }
            m = mp_max;
        }
    }
    if po == 0 as ::core::ffi::c_int {
        'port_c_scope_24133: {
            if m == 1 as ::core::ffi::c_int {
                'port_c_scope_24338: {
                    h2 = *CGlobals::NormK.offset(m as isize)
                        - *CGlobals::NormK.offset((m - 1 as ::core::ffi::c_int) as isize);
                    h3 = *CGlobals::NormK.offset((m + 1 as ::core::ffi::c_int) as isize)
                        - *CGlobals::NormK.offset(m as isize);
                    f2 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset((m - 1 as ::core::ffi::c_int) as isize);
                    f3 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset(m as isize);
                    f4 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset((m + 1 as ::core::ffi::c_int) as isize);
                    h1 = -(h2 + h3);
                    f1 = f4;
                }
            } else if m == CGlobals::Ngrid_NormK - 1 as ::core::ffi::c_int {
                'port_c_scope_24341: {
                    h1 = *CGlobals::NormK.offset((m - 1 as ::core::ffi::c_int) as isize)
                        - *CGlobals::NormK.offset((m - 2 as ::core::ffi::c_int) as isize);
                    h2 = *CGlobals::NormK.offset(m as isize)
                        - *CGlobals::NormK.offset((m - 1 as ::core::ffi::c_int) as isize);
                    f1 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset((m - 2 as ::core::ffi::c_int) as isize);
                    f2 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset((m - 1 as ::core::ffi::c_int) as isize);
                    f3 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset(m as isize);
                    h3 = -(h1 + h2);
                    f4 = f1;
                }
            } else {
                'port_c_scope_24342: {
                    h1 = *CGlobals::NormK.offset((m - 1 as ::core::ffi::c_int) as isize)
                        - *CGlobals::NormK.offset((m - 2 as ::core::ffi::c_int) as isize);
                    h2 = *CGlobals::NormK.offset(m as isize)
                        - *CGlobals::NormK.offset((m - 1 as ::core::ffi::c_int) as isize);
                    h3 = *CGlobals::NormK.offset((m + 1 as ::core::ffi::c_int) as isize)
                        - *CGlobals::NormK.offset(m as isize);
                    f1 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset((m - 2 as ::core::ffi::c_int) as isize);
                    f2 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset((m - 1 as ::core::ffi::c_int) as isize);
                    f3 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset(m as isize);
                    f4 = *(*(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                        .offset(Gensi as isize))
                    .offset(L as isize))
                    .offset((m + 1 as ::core::ffi::c_int) as isize);
                }
            }
            g1 = ((f3 - f2) * h1 / h2 + (f2 - f1) * h2 / h1) / (h1 + h2);
            g2 = ((f4 - f3) * h2 / h3 + (f3 - f2) * h3 / h2) / (h2 + h3);
            x1 = R - *CGlobals::NormK.offset((m - 1 as ::core::ffi::c_int) as isize);
            x2 = R - *CGlobals::NormK.offset(m as isize);
            y1 = x1 / h2;
            y2 = x2 / h2;
            f = y2 * y2 * (3.0f64 * f2 + h2 * g1 + (2.0f64 * f2 + h2 * g1) * y2)
                + y1 * y1 * (3.0f64 * f3 - h2 * g2 - (2.0f64 * f3 - h2 * g2) * y1);
            result = f;
        }
    }
    return result;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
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
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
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
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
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
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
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
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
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
        pub(super) static mut T_switch: ::core::ffi::c_int;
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
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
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
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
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
        pub(super) static mut command: [::core::ffi::c_char; 500];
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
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
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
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
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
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
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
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
pub struct ompi_request_t {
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
