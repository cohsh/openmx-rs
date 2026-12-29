extern "C" {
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
    fn rnd(width: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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

#[no_mangle]
/// # Safety
/// The crate-level raw-source contract applies to every reached access and call.
pub unsafe extern "C" fn Set_OLP_Kin(
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut size_SumS0: ::core::ffi::c_int = 0;
    let mut size_TmpOLP: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut OneD_Nloop: ::core::ffi::c_int = 0;
    let mut OneD2Mc_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut OneD2h_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if firsttime != 0 {
        'port_c_scope_18594: {
            size_SumS0 = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int)
                * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize];
            size_TmpOLP = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int)
                * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                * (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int)
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                * (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int);
            PrintMemory(
                b"Set_OLP_Kin: SumS0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumS0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: SumK0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumS0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: SumSr0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumS0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: SumKr0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumS0 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpOLP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpOLPr\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpOLPt\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpOLPp\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpKin\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpKinr\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpKint\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Set_OLP_Kin: TmpKinp\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpOLP as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_10237: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_18552: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_18554: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_18558: {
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
    'port_c_scope_10241: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_18458: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_18460: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_18464: {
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
    crate::port_openmp::parallel(&|| 'port_c_scope_10242: {
        let mut Nloop: ::core::ffi::c_int = 0;
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut Rnh: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut Ls: ::core::ffi::c_int = 0;
        let mut L0: ::core::ffi::c_int = 0;
        let mut Mul0: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut Mul1: ::core::ffi::c_int = 0;
        let mut M0: ::core::ffi::c_int = 0;
        let mut M1: ::core::ffi::c_int = 0;
        let mut Lmax_Four_Int: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut l: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut p: ::core::ffi::c_int = 0;
        let mut num0: ::core::ffi::c_int = 0;
        let mut num1: ::core::ffi::c_int = 0;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut dx: ::core::ffi::c_double = 0.;
        let mut dy: ::core::ffi::c_double = 0.;
        let mut dz: ::core::ffi::c_double = 0.;
        let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
        let mut theta: ::core::ffi::c_double = 0.;
        let mut phi: ::core::ffi::c_double = 0.;
        let mut h: ::core::ffi::c_double = 0.;
        let mut Bessel_Pro0: ::core::ffi::c_double = 0.;
        let mut Bessel_Pro1: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp2: ::core::ffi::c_double = 0.;
        let mut tmp3: ::core::ffi::c_double = 0.;
        let mut tmp4: ::core::ffi::c_double = 0.;
        let mut siT: ::core::ffi::c_double = 0.;
        let mut coT: ::core::ffi::c_double = 0.;
        let mut siP: ::core::ffi::c_double = 0.;
        let mut coP: ::core::ffi::c_double = 0.;
        let mut kmin: ::core::ffi::c_double = 0.;
        let mut kmax: ::core::ffi::c_double = 0.;
        let mut Sk: ::core::ffi::c_double = 0.;
        let mut Dk: ::core::ffi::c_double = 0.;
        let mut r: ::core::ffi::c_double = 0.;
        let mut sj: ::core::ffi::c_double = 0.;
        let mut sjp: ::core::ffi::c_double = 0.;
        let mut coe0: ::core::ffi::c_double = 0.;
        let mut coe1: ::core::ffi::c_double = 0.;
        let mut Normk: ::core::ffi::c_double = 0.;
        let mut Normk2: ::core::ffi::c_double = 0.;
        let mut gant: ::core::ffi::c_double = 0.;
        let mut SH: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHt: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHp: [::core::ffi::c_double; 2] = [0.; 2];
        let mut SphB: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut SphBp: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut tmp_SphB: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut tmp_SphBp: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut SumS0: *mut *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
        let mut SumK0: *mut *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
        let mut SumSr0: *mut *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
        let mut SumKr0: *mut *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
        let mut CsumS_Lx: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumS_Ly: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumS_Lz: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumS0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumK0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumKr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumKt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumKp: dcomplex = dcomplex { r: 0., i: 0. };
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
        let mut TmpOLP: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpOLPr: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpOLPt: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpOLPp: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpKin: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpKinr: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpKint: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpKinp: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut CmatS0: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSr: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSt: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSp: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatK0: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatKr: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatKt: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatKp: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        TmpOLP = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        TmpOLPr = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        TmpOLPt = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        TmpOLPp = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        TmpKin = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        TmpKinr = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        TmpKint = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        TmpKinp = Allocate6D_dcomplex(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        SumS0 = Allocate4D_double(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
        );
        SumK0 = Allocate4D_double(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
        );
        SumSr0 = Allocate4D_double(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
        );
        SumKr0 = Allocate4D_double(
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
            CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int,
            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize],
        );
        CmatS0 = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        CmatSr = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        CmatSt = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        CmatSp = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        CmatK0 = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        CmatKr = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        CmatKt = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        CmatKp = Allocate2D_dcomplex(
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int,
        );
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_10354: {
            Nloop = OMPID * OneD_Nloop / Nthrds;
            while Nloop < (OMPID + 1 as ::core::ffi::c_int) * OneD_Nloop / Nthrds {
                'port_c_scope_10666: {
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
                    kmin = 'port_macro_expr_16433_16435: { Radial_kmin };
                    kmax = CGlobals::PAO_Nkmax;
                    Sk = kmax + kmin;
                    Dk = kmax - kmin;
                    'port_c_scope_10691: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_16006: {
                                'port_c_scope_16007: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_16011: {
                                            'port_c_scope_16012: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_16016: {
                                                        'port_c_scope_16017: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Hwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_16021: {
                                                                    'port_c_scope_16022: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_16026: {
                                                                                'port_c_scope_16027: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_16031: {
                                                                                            *(*(*(*(*(*TmpOLP.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpOLPr.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpOLPt.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpOLPp.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpKin.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpKinr.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpKint.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpKinp.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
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
                                                                Mul1 += 1;
                                                            }
                                                        }
                                                    }
                                                    L1 += 1;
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
                    if *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize)
                        < *CGlobals::Spe_MaxL_Basis.offset(Hwan as isize)
                    {
                        Lmax_Four_Int = 2 as ::core::ffi::c_int
                            * *CGlobals::Spe_MaxL_Basis.offset(Hwan as isize);
                    } else {
                        Lmax_Four_Int = 2 as ::core::ffi::c_int
                            * *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize);
                    }
                    SphB = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_10694: {
                        l = 0 as ::core::ffi::c_int;
                        while l < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_15923: {
                                let fresh0 = &raw mut *SphB.offset(l as isize);
                                *fresh0 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (CGlobals::OneD_Grid + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            l += 1;
                        }
                    }
                    SphBp = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_10696: {
                        l = 0 as ::core::ffi::c_int;
                        while l < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_15875: {
                                let fresh1 = &raw mut *SphBp.offset(l as isize);
                                *fresh1 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (CGlobals::OneD_Grid + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            l += 1;
                        }
                    }
                    tmp_SphB = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    tmp_SphBp = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    h = (kmax - kmin) / CGlobals::OneD_Grid as ::core::ffi::c_double;
                    'port_c_scope_10700: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= CGlobals::OneD_Grid {
                            'port_c_scope_15740: {
                                Normk = kmin + i as ::core::ffi::c_double * h;
                                Spherical_Bessel(Normk * r, Lmax_Four_Int, tmp_SphB, tmp_SphBp);
                                'port_c_scope_15743: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= Lmax_Four_Int {
                                        'port_c_scope_15747: {
                                            *(*SphB.offset(l as isize)).offset(i as isize) =
                                                *tmp_SphB.offset(l as isize);
                                            *(*SphBp.offset(l as isize)).offset(i as isize) =
                                                *tmp_SphBp.offset(l as isize);
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    free(tmp_SphB as *mut ::core::ffi::c_void);
                    free(tmp_SphBp as *mut ::core::ffi::c_void);
                    'port_c_scope_10703: {
                        l = 0 as ::core::ffi::c_int;
                        while l <= Lmax_Four_Int {
                            'port_c_scope_13886: {
                                'port_c_scope_13887: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                                        'port_c_scope_15563: {
                                            'port_c_scope_15564: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(Cwan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_15568: {
                                                        'port_c_scope_15569: {
                                                            L1 = 0 as ::core::ffi::c_int;
                                                            while L1
                                                                <= *CGlobals::Spe_MaxL_Basis
                                                                    .offset(Hwan as isize)
                                                            {
                                                                'port_c_scope_15573: {
                                                                    'port_c_scope_15574: {
                                                                        Mul1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while Mul1
                                                                            < *(*CGlobals::Spe_Num_Basis
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                ))
                                                                            .offset(L1 as isize)
                                                                        {
                                                                            'port_c_scope_15578: {
                                                                                *(*(*(*SumS0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L1 as isize))
                                                                                    .offset(Mul1 as isize) = 0.0f64;
                                                                                *(*(*(*SumK0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L1 as isize))
                                                                                    .offset(Mul1 as isize) = 0.0f64;
                                                                                *(*(*(*SumSr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L1 as isize))
                                                                                    .offset(Mul1 as isize) = 0.0f64;
                                                                                *(*(*(*SumKr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L1 as isize))
                                                                                    .offset(Mul1 as isize) = 0.0f64;
                                                                            }
                                                                            Mul1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                L1 += 1;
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
                                h = (kmax - kmin) / CGlobals::OneD_Grid as ::core::ffi::c_double;
                                'port_c_scope_13889: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i <= CGlobals::OneD_Grid {
                                        'port_c_scope_15216: {
                                            if i == 0 as ::core::ffi::c_int
                                                || i == CGlobals::OneD_Grid
                                            {
                                                coe0 = 0.50f64;
                                            } else {
                                                coe0 = 1.00f64;
                                            }
                                            Normk = kmin + i as ::core::ffi::c_double * h;
                                            Normk2 = Normk * Normk;
                                            sj = *(*SphB.offset(l as isize)).offset(i as isize);
                                            sjp = *(*SphBp.offset(l as isize)).offset(i as isize);
                                            'port_c_scope_15222: {
                                                L0 = 0 as ::core::ffi::c_int;
                                                while L0
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_15226: {
                                                        'port_c_scope_15227: {
                                                            Mul0 = 0 as ::core::ffi::c_int;
                                                            while Mul0
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_15231: {
                                                                    Bessel_Pro0 = RF_BesselF(
                                                                        Cwan, L0, Mul0, Normk,
                                                                    );
                                                                    tmp0 = coe0
                                                                        * h
                                                                        * Normk2
                                                                        * Bessel_Pro0;
                                                                    tmp1 = tmp0 * sj;
                                                                    tmp2 = tmp0 * Normk * sjp;
                                                                    'port_c_scope_15236: {
                                                                        L1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while L1
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_15240: {
                                                                                'port_c_scope_15241: {
                                                                                    Mul1 = 0 as ::core::ffi::c_int;
                                                                                    while Mul1
                                                                                        < *(*CGlobals::Spe_Num_Basis.offset(Hwan as isize))
                                                                                            .offset(L1 as isize)
                                                                                    {
                                                                                        'port_c_scope_15245: {
                                                                                            Bessel_Pro1 = RF_BesselF(Hwan, L1, Mul1, Normk);
                                                                                            tmp3 = tmp1 * Bessel_Pro1;
                                                                                            tmp4 = tmp2 * Bessel_Pro1;
                                                                                            *(*(*(*SumS0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize) += tmp3;
                                                                                            *(*(*(*SumK0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize) += tmp3 * Normk2;
                                                                                            *(*(*(*SumSr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize) += tmp4;
                                                                                            *(*(*(*SumKr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize) += tmp4 * Normk2;
                                                                                        }
                                                                                        Mul1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            L1 += 1;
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
                                    'port_c_scope_15093: {
                                        'port_c_scope_15094: {
                                            L0 = 0 as ::core::ffi::c_int;
                                            while L0
                                                <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize)
                                            {
                                                'port_c_scope_15098: {
                                                    'port_c_scope_15099: {
                                                        Mul0 = 0 as ::core::ffi::c_int;
                                                        while Mul0
                                                            < *(*CGlobals::Spe_Num_Basis
                                                                .offset(Cwan as isize))
                                                            .offset(L0 as isize)
                                                        {
                                                            'port_c_scope_15103: {
                                                                'port_c_scope_15104: {
                                                                    L1 = 0 as ::core::ffi::c_int;
                                                                    while L1
                                                                        <= *CGlobals::Spe_MaxL_Basis
                                                                            .offset(Hwan as isize)
                                                                    {
                                                                        'port_c_scope_15108: {
                                                                            'port_c_scope_15109: {
                                                                                Mul1 = 0 as ::core::ffi::c_int;
                                                                                while Mul1
                                                                                    < *(*CGlobals::Spe_Num_Basis.offset(Hwan as isize))
                                                                                        .offset(L1 as isize)
                                                                                {
                                                                                    'port_c_scope_15113: {
                                                                                        *(*(*(*SumSr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                            .offset(L1 as isize))
                                                                                            .offset(Mul1 as isize) = 0.0f64;
                                                                                        *(*(*(*SumKr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                            .offset(L1 as isize))
                                                                                            .offset(Mul1 as isize) = 0.0f64;
                                                                                    }
                                                                                    Mul1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        L1 += 1;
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
                                'port_c_scope_13891: {
                                    m = -l;
                                    while m <= l {
                                        'port_c_scope_13895: {
                                            ComplexSH(
                                                l,
                                                m,
                                                theta,
                                                phi,
                                                &raw mut SH as *mut ::core::ffi::c_double,
                                                &raw mut dSHt as *mut ::core::ffi::c_double,
                                                &raw mut dSHp as *mut ::core::ffi::c_double,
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
                                            'port_c_scope_13903: {
                                                L0 = 0 as ::core::ffi::c_int;
                                                while L0
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_13907: {
                                                        'port_c_scope_13908: {
                                                            Mul0 = 0 as ::core::ffi::c_int;
                                                            while Mul0
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_13912: {
                                                                    'port_c_scope_13913: {
                                                                        L1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while L1
                                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_13917: {
                                                                                'port_c_scope_13918: {
                                                                                    Mul1 = 0 as ::core::ffi::c_int;
                                                                                    while Mul1
                                                                                        < *(*CGlobals::Spe_Num_Basis.offset(Hwan as isize))
                                                                                            .offset(L1 as isize)
                                                                                    {
                                                                                        'port_c_scope_13922: {
                                                                                            Ls = -L0 + L1 + l;
                                                                                            if abs(L1 - l) <= L0 && L0 <= L1 + l {
                                                                                                'port_c_scope_13926: {
                                                                                                    Cpow = Im_pow(-(1 as ::core::ffi::c_int), Ls);
                                                                                                    CY1 = Cmul(Cpow, CY);
                                                                                                    CYt1 = Cmul(Cpow, CYt);
                                                                                                    CYp1 = Cmul(Cpow, CYp);
                                                                                                    'port_c_scope_13931: {
                                                                                                        M0 = -L0;
                                                                                                        while M0 <= L0 {
                                                                                                            'port_c_scope_13935: {
                                                                                                                M1 = M0 - m;
                                                                                                                if abs(M1) <= L1 {
                                                                                                                    'port_c_scope_13939: {
                                                                                                                        gant = Gaunt(L0, M0, L1, M1, l, m);
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumS0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CY1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpOLP.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpOLP.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumSr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CY1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpOLPr.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpOLPr.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumS0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CYt1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpOLPt.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpOLPt.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumS0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CYp1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpOLPp.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpOLPp.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumK0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CY1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpKin.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpKin.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumKr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CY1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpKinr.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpKinr.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumK0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CYt1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpKint.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpKint.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp2,
                                                                                                                        );
                                                                                                                        tmp0 = gant
                                                                                                                            * *(*(*(*SumK0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize);
                                                                                                                        Ctmp2 = CRmul(CYp1, tmp0);
                                                                                                                        *(*(*(*(*(*TmpKinp.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpKinp.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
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
                                                                                        Mul1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            L1 += 1;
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
                            l += 1;
                        }
                    }
                    'port_c_scope_10704: {
                        l = 0 as ::core::ffi::c_int;
                        while l < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_13860: {
                                free(*SphB.offset(l as isize) as *mut ::core::ffi::c_void);
                            }
                            l += 1;
                        }
                    }
                    free(SphB as *mut ::core::ffi::c_void);
                    'port_c_scope_10706: {
                        l = 0 as ::core::ffi::c_int;
                        while l < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_13825: {
                                free(*SphBp.offset(l as isize) as *mut ::core::ffi::c_void);
                            }
                            l += 1;
                        }
                    }
                    free(SphBp as *mut ::core::ffi::c_void);
                    num0 = 0 as ::core::ffi::c_int;
                    'port_c_scope_10709: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_10735: {
                                'port_c_scope_10736: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_10740: {
                                            num1 = 0 as ::core::ffi::c_int;
                                            'port_c_scope_10742: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_10760: {
                                                        'port_c_scope_10761: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Hwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_10765: {
                                                                    'port_c_scope_10766: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_13020: {
                                                                                'port_c_scope_13021: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_13025: {
                                                                                            CsumS0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumSr = Complex(0.0f64, 0.0f64);
                                                                                            CsumSt = Complex(0.0f64, 0.0f64);
                                                                                            CsumSp = Complex(0.0f64, 0.0f64);
                                                                                            CsumK0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumKr = Complex(0.0f64, 0.0f64);
                                                                                            CsumKt = Complex(0.0f64, 0.0f64);
                                                                                            CsumKp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_13034: {
                                                                                                k = -L0;
                                                                                                while k <= L0 {
                                                                                                    'port_c_scope_13190: {
                                                                                                        Ctmp1 = Conjg(
                                                                                                            CGlobals::Comp2Real[L0
                                                                                                                as usize][(L0 + M0) as usize][(L0 + k) as usize],
                                                                                                        );
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpOLP.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumS0 = Cadd(CsumS0, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpOLPr.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSr = Cadd(CsumSr, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpOLPt.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSt = Cadd(CsumSt, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpOLPp.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSp = Cadd(CsumSp, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpKin.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumK0 = Cadd(CsumK0, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpKinr.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumKr = Cadd(CsumKr, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpKint.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumKt = Cadd(CsumKt, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpKinp.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumKp = Cadd(CsumKp, Ctmp2);
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            *(*CmatS0.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumS0;
                                                                                            *(*CmatSr.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumSr;
                                                                                            *(*CmatSt.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumSt;
                                                                                            *(*CmatSp.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumSp;
                                                                                            *(*CmatK0.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumK0;
                                                                                            *(*CmatKr.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumKr;
                                                                                            *(*CmatKt.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumKt;
                                                                                            *(*CmatKp.offset((L0 + M0) as isize))
                                                                                                .offset((L1 + M1) as isize) = CsumKp;
                                                                                        }
                                                                                        M1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            M0 += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_10767: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_10785: {
                                                                                'port_c_scope_10786: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_10790: {
                                                                                            CsumS_Lx = Complex(0.0f64, 0.0f64);
                                                                                            CsumS_Ly = Complex(0.0f64, 0.0f64);
                                                                                            CsumS_Lz = Complex(0.0f64, 0.0f64);
                                                                                            CsumS0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumSr = Complex(0.0f64, 0.0f64);
                                                                                            CsumSt = Complex(0.0f64, 0.0f64);
                                                                                            CsumSp = Complex(0.0f64, 0.0f64);
                                                                                            CsumK0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumKr = Complex(0.0f64, 0.0f64);
                                                                                            CsumKt = Complex(0.0f64, 0.0f64);
                                                                                            CsumKp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_10802: {
                                                                                                k = -L1;
                                                                                                while k <= L1 {
                                                                                                    'port_c_scope_12006: {
                                                                                                        if k < L1 {
                                                                                                            'port_c_scope_12798: {
                                                                                                                coe0 = sqrt(
                                                                                                                    ((L1 - k) * (L1 + k + 1 as ::core::ffi::c_int))
                                                                                                                        as ::core::ffi::c_double,
                                                                                                                );
                                                                                                                Ctmp1 = Cmul(
                                                                                                                    *(*CmatS0.offset((L0 + M0) as isize))
                                                                                                                        .offset((L1 + k + 1 as ::core::ffi::c_int) as isize),
                                                                                                                    CGlobals::Comp2Real[L1
                                                                                                                        as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                                );
                                                                                                                Ctmp1.r = 0.5f64 * coe0 * Ctmp1.r;
                                                                                                                Ctmp1.i = 0.5f64 * coe0 * Ctmp1.i;
                                                                                                                CsumS_Lx = Cadd(CsumS_Lx, Ctmp1);
                                                                                                            }
                                                                                                        }
                                                                                                        if -L1 < k {
                                                                                                            'port_c_scope_12690: {
                                                                                                                coe1 = sqrt(
                                                                                                                    ((L1 + k) * (L1 - k + 1 as ::core::ffi::c_int))
                                                                                                                        as ::core::ffi::c_double,
                                                                                                                );
                                                                                                                Ctmp1 = Cmul(
                                                                                                                    *(*CmatS0.offset((L0 + M0) as isize))
                                                                                                                        .offset((L1 + k - 1 as ::core::ffi::c_int) as isize),
                                                                                                                    CGlobals::Comp2Real[L1
                                                                                                                        as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                                );
                                                                                                                Ctmp1.r = 0.5f64 * coe1 * Ctmp1.r;
                                                                                                                Ctmp1.i = 0.5f64 * coe1 * Ctmp1.i;
                                                                                                                CsumS_Lx = Cadd(CsumS_Lx, Ctmp1);
                                                                                                            }
                                                                                                        }
                                                                                                        if k < L1 {
                                                                                                            'port_c_scope_12604: {
                                                                                                                Ctmp1 = Cmul(
                                                                                                                    *(*CmatS0.offset((L0 + M0) as isize))
                                                                                                                        .offset((L1 + k + 1 as ::core::ffi::c_int) as isize),
                                                                                                                    CGlobals::Comp2Real[L1
                                                                                                                        as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                                );
                                                                                                                Ctmp2.r = 0.5f64 * coe0 * Ctmp1.i;
                                                                                                                Ctmp2.i = -0.5f64 * coe0 * Ctmp1.r;
                                                                                                                CsumS_Ly = Cadd(CsumS_Ly, Ctmp2);
                                                                                                            }
                                                                                                        }
                                                                                                        if -L1 < k {
                                                                                                            'port_c_scope_12516: {
                                                                                                                Ctmp1 = Cmul(
                                                                                                                    *(*CmatS0.offset((L0 + M0) as isize))
                                                                                                                        .offset((L1 + k - 1 as ::core::ffi::c_int) as isize),
                                                                                                                    CGlobals::Comp2Real[L1
                                                                                                                        as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                                );
                                                                                                                Ctmp2.r = -0.5f64 * coe1 * Ctmp1.i;
                                                                                                                Ctmp2.i = 0.5f64 * coe1 * Ctmp1.r;
                                                                                                                CsumS_Ly = Cadd(CsumS_Ly, Ctmp2);
                                                                                                            }
                                                                                                        }
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatS0.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        Ctmp1.r = k as ::core::ffi::c_double * Ctmp1.r;
                                                                                                        Ctmp1.i = k as ::core::ffi::c_double * Ctmp1.i;
                                                                                                        CsumS_Lz = Cadd(CsumS_Lz, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatS0.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumS0 = Cadd(CsumS0, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatSr.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumSr = Cadd(CsumSr, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatSt.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumSt = Cadd(CsumSt, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatSp.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumSp = Cadd(CsumSp, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatK0.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumK0 = Cadd(CsumK0, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatKr.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumKr = Cadd(CsumKr, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatKt.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumKt = Cadd(CsumKt, Ctmp1);
                                                                                                        Ctmp1 = Cmul(
                                                                                                            *(*CmatKp.offset((L0 + M0) as isize))
                                                                                                                .offset((L1 + k) as isize),
                                                                                                            CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize],
                                                                                                        );
                                                                                                        CsumKp = Cadd(CsumKp, Ctmp1);
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            *(*(*(*(*CGlobals::OLP_L.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 8.0f64 * CsumS_Lx.i;
                                                                                            *(*(*(*(*CGlobals::OLP_L.offset(1 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 8.0f64 * CsumS_Ly.i;
                                                                                            *(*(*(*(*CGlobals::OLP_L.offset(2 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 8.0f64 * CsumS_Lz.i;
                                                                                            *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 8.0f64 * CsumS0.r
                                                                                                + 1.0f64 * rnd(1.0e-13f64);
                                                                                            *(*(*(*(*H0.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 4.0f64 * CsumK0.r;
                                                                                            if h_AN != 0 as ::core::ffi::c_int {
                                                                                                'port_c_scope_10810: {
                                                                                                    if fabs(siT) < 10e-14f64 {
                                                                                                        'port_c_scope_11028: {
                                                                                                            *(*(*(*(*OLP.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumSr.r + coT * coP / r * CsumSt.r);
                                                                                                            *(*(*(*(*OLP.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumSr.r + coT * siP / r * CsumSt.r);
                                                                                                            *(*(*(*(*OLP.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumSr.r - siT / r * CsumSt.r);
                                                                                                            *(*(*(*(*H0.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -4.0f64
                                                                                                                * (siT * coP * CsumKr.r + coT * coP / r * CsumKt.r);
                                                                                                            *(*(*(*(*H0.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -4.0f64
                                                                                                                * (siT * siP * CsumKr.r + coT * siP / r * CsumKt.r);
                                                                                                            *(*(*(*(*H0.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -4.0f64
                                                                                                                * (coT * CsumKr.r - siT / r * CsumKt.r);
                                                                                                        }
                                                                                                    } else {
                                                                                                        'port_c_scope_11029: {
                                                                                                            *(*(*(*(*OLP.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumSr.r + coT * coP / r * CsumSt.r
                                                                                                                    - siP / siT / r * CsumSp.r);
                                                                                                            *(*(*(*(*OLP.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumSr.r + coT * siP / r * CsumSt.r
                                                                                                                    + coP / siT / r * CsumSp.r);
                                                                                                            *(*(*(*(*OLP.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumSr.r - siT / r * CsumSt.r);
                                                                                                            *(*(*(*(*H0.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -4.0f64
                                                                                                                * (siT * coP * CsumKr.r + coT * coP / r * CsumKt.r
                                                                                                                    - siP / siT / r * CsumKp.r);
                                                                                                            *(*(*(*(*H0.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -4.0f64
                                                                                                                * (siT * siP * CsumKr.r + coT * siP / r * CsumKt.r
                                                                                                                    + coP / siT / r * CsumKp.r);
                                                                                                            *(*(*(*(*H0.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -4.0f64
                                                                                                                * (coT * CsumKr.r - siT / r * CsumKt.r);
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            } else {
                                                                                                'port_c_scope_10811: {
                                                                                                    *(*(*(*(*OLP.offset(1 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*OLP.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*OLP.offset(3 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*H0.offset(1 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*H0.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*H0.offset(3 as ::core::ffi::c_int as isize))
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
                                                                Mul1 += 1;
                                                            }
                                                        }
                                                    }
                                                    L1 += 1;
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
                    dtime(&raw mut Etime_atom);
                    crate::port_openmp::port_critical(|| {
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    });
                }
                Nloop += 1;
            }
        }
        Free6D_dcomplex(TmpOLP);
        Free6D_dcomplex(TmpOLPr);
        Free6D_dcomplex(TmpOLPt);
        Free6D_dcomplex(TmpOLPp);
        Free6D_dcomplex(TmpKin);
        Free6D_dcomplex(TmpKinr);
        Free6D_dcomplex(TmpKint);
        Free6D_dcomplex(TmpKinp);
        Free4D_double(SumS0);
        Free4D_double(SumK0);
        Free4D_double(SumSr0);
        Free4D_double(SumKr0);
        Free2D_dcomplex(CmatS0);
        Free2D_dcomplex(CmatSr);
        Free2D_dcomplex(CmatSt);
        Free2D_dcomplex(CmatSp);
        Free2D_dcomplex(CmatK0);
        Free2D_dcomplex(CmatKr);
        Free2D_dcomplex(CmatKt);
        Free2D_dcomplex(CmatKp);
    });
    free(OneD2h_AN as *mut ::core::ffi::c_void);
    free(OneD2Mc_AN as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
#[inline]
unsafe extern "C" fn Allocate6D_dcomplex(
    mut size_1: ::core::ffi::c_int,
    mut size_2: ::core::ffi::c_int,
    mut size_3: ::core::ffi::c_int,
    mut size_4: ::core::ffi::c_int,
    mut size_5: ::core::ffi::c_int,
    mut size_6: ::core::ffi::c_int,
) -> *mut *mut *mut *mut *mut *mut dcomplex {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut buffer: *mut *mut *mut *mut *mut *mut dcomplex = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(size_1 as size_t),
    )
        as *mut *mut *mut *mut *mut *mut dcomplex;
    let fresh10 = &raw mut *buffer.offset(0 as ::core::ffi::c_int as isize);
    *fresh10 = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t),
    ) as *mut *mut *mut *mut *mut dcomplex;
    let fresh11 = &raw mut *(*buffer.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh11 = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t)
            .wrapping_mul(size_3 as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    let fresh12 = &raw mut *(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *fresh12 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t)
            .wrapping_mul(size_3 as size_t)
            .wrapping_mul(size_4 as size_t),
    ) as *mut *mut *mut dcomplex;
    let fresh13 = &raw mut *(*(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *fresh13 = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t)
            .wrapping_mul(size_3 as size_t)
            .wrapping_mul(size_4 as size_t)
            .wrapping_mul(size_5 as size_t),
    ) as *mut *mut dcomplex;
    let fresh14 = &raw mut *(*(*(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *fresh14 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t)
            .wrapping_mul(size_3 as size_t)
            .wrapping_mul(size_4 as size_t)
            .wrapping_mul(size_5 as size_t)
            .wrapping_mul(size_6 as size_t),
    ) as *mut dcomplex;
    'port_c_scope_17543: {
        i = 0 as ::core::ffi::c_int;
        while i < size_1 {
            'port_c_scope_17560: {
                let fresh15 = &raw mut *buffer.offset(i as isize);
                *fresh15 = (*buffer.offset(0 as ::core::ffi::c_int as isize))
                    .offset((i * size_2) as isize);
                'port_c_scope_17562: {
                    j = 0 as ::core::ffi::c_int;
                    while j < size_2 {
                        'port_c_scope_17566: {
                            let fresh16 = &raw mut *(*buffer.offset(i as isize)).offset(j as isize);
                            *fresh16 = (*(*buffer.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(((i * size_2 + j) * size_3) as isize);
                            'port_c_scope_17568: {
                                k = 0 as ::core::ffi::c_int;
                                while k < size_3 {
                                    'port_c_scope_17572: {
                                        let fresh17 = &raw mut *(*(*buffer.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        *fresh17 = (*(*(*buffer
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(
                                            (((i * size_2 + j) * size_3 + k) * size_4) as isize,
                                        );
                                        'port_c_scope_17574: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l < size_4 {
                                                'port_c_scope_17578: {
                                                    let fresh18 = &raw mut *(*(*(*buffer
                                                        .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize))
                                                    .offset(l as isize);
                                                    *fresh18 = (*(*(*(*buffer.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(
                                                        ((((i * size_2 + j) * size_3 + k) * size_4
                                                            + l)
                                                            * size_5)
                                                            as isize,
                                                    );
                                                    'port_c_scope_17580: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < size_5 {
                                                            'port_c_scope_17584: {
                                                                let fresh19 =
                                                                    &raw mut *(*(*(*(*buffer
                                                                        .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize))
                                                                    .offset(m as isize);
                                                                *fresh19 = (*(*(*(*(*buffer
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (((((i * size_2 + j)
                                                                        * size_3
                                                                        + k)
                                                                        * size_4
                                                                        + l)
                                                                        * size_5
                                                                        + m)
                                                                        * size_6)
                                                                        as isize,
                                                                );
                                                                'port_c_scope_17586: {
                                                                    p = 0 as ::core::ffi::c_int;
                                                                    while p < size_6 {
                                                                        *(*(*(*(*(*buffer
                                                                            .offset(
                                                                                i as isize,
                                                                            ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize))
                                                                        .offset(p as isize) =
                                                                            Complex(0.0f64, 0.0f64);
                                                                        p += 1;
                                                                    }
                                                                }
                                                            }
                                                            m += 1;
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
            i += 1;
        }
    }
    return buffer;
}
#[inline]
unsafe extern "C" fn Allocate4D_double(
    mut size_1: ::core::ffi::c_int,
    mut size_2: ::core::ffi::c_int,
    mut size_3: ::core::ffi::c_int,
    mut size_4: ::core::ffi::c_int,
) -> *mut *mut *mut *mut ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut buffer: *mut *mut *mut *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(size_1 as size_t),
    )
        as *mut *mut *mut *mut ::core::ffi::c_double;
    let fresh4 = &raw mut *buffer.offset(0 as ::core::ffi::c_int as isize);
    *fresh4 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    let fresh5 = &raw mut *(*buffer.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh5 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t)
            .wrapping_mul(size_3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    let fresh6 = &raw mut *(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *fresh6 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t)
            .wrapping_mul(size_3 as size_t)
            .wrapping_mul(size_4 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_17119: {
        i = 0 as ::core::ffi::c_int;
        while i < size_1 {
            'port_c_scope_17136: {
                let fresh7 = &raw mut *buffer.offset(i as isize);
                *fresh7 = (*buffer.offset(0 as ::core::ffi::c_int as isize))
                    .offset((i * size_2) as isize);
                'port_c_scope_17138: {
                    j = 0 as ::core::ffi::c_int;
                    while j < size_2 {
                        'port_c_scope_17142: {
                            let fresh8 = &raw mut *(*buffer.offset(i as isize)).offset(j as isize);
                            *fresh8 = (*(*buffer.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(((i * size_2 + j) * size_3) as isize);
                            'port_c_scope_17144: {
                                k = 0 as ::core::ffi::c_int;
                                while k < size_3 {
                                    'port_c_scope_17148: {
                                        let fresh9 = &raw mut *(*(*buffer.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        *fresh9 = (*(*(*buffer
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(
                                            (((i * size_2 + j) * size_3 + k) * size_4) as isize,
                                        );
                                        'port_c_scope_17150: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l < size_4 {
                                                'port_c_scope_17154: {
                                                    *(*(*(*buffer.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize))
                                                    .offset(l as isize) = 0.0f64;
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
    return buffer;
}
#[inline]
unsafe extern "C" fn Allocate2D_dcomplex(
    mut size_1: ::core::ffi::c_int,
    mut size_2: ::core::ffi::c_int,
) -> *mut *mut dcomplex {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut buffer: *mut *mut dcomplex =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(size_1 as size_t))
            as *mut *mut dcomplex;
    let fresh2 = &raw mut *buffer.offset(0 as ::core::ffi::c_int as isize);
    *fresh2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(size_1 as size_t)
            .wrapping_mul(size_2 as size_t),
    ) as *mut dcomplex;
    'port_c_scope_16765: {
        i = 0 as ::core::ffi::c_int;
        while i < size_1 {
            'port_c_scope_16782: {
                let fresh3 = &raw mut *buffer.offset(i as isize);
                *fresh3 = (*buffer.offset(0 as ::core::ffi::c_int as isize))
                    .offset((i * size_2) as isize);
                'port_c_scope_16784: {
                    j = 0 as ::core::ffi::c_int;
                    while j < size_2 {
                        'port_c_scope_16788: {
                            *(*buffer.offset(i as isize)).offset(j as isize) =
                                Complex(0.0f64, 0.0f64);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    return buffer;
}
#[no_mangle]
/// # Safety
/// The crate-level raw-source contract applies to every reached access and call.
pub unsafe extern "C" fn Free6D_dcomplex(mut buffer: *mut *mut *mut *mut *mut *mut dcomplex) {
    free(
        *(*(*(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
    );
    free(
        *(*(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
    );
    free(
        *(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
    );
    free(
        *(*buffer.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_void,
    );
    free(*buffer.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
/// # Safety
/// The crate-level raw-source contract applies to every reached access and call.
pub unsafe extern "C" fn Free4D_double(mut buffer: *mut *mut *mut *mut ::core::ffi::c_double) {
    free(
        *(*(*buffer.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
    );
    free(
        *(*buffer.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_void,
    );
    free(*buffer.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
}
#[no_mangle]
/// # Safety
/// The crate-level raw-source contract applies to every reached access and call.
pub unsafe extern "C" fn Free2D_dcomplex(mut buffer: *mut *mut dcomplex) {
    free(*buffer.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(buffer as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(crate) static mut mpi_comm_level1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(crate) static mut MPI_COMM_WORLD1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(crate) static mut SpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut SpeBasis: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut SpeBasisName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut SpeVPS: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_AtomicMass: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EH0_scaling: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut SO_factor: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Hub_U_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Hund_J_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Nonzero_UJ: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Coulomb_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut AMF_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Bessel_j_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Bessel_h_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OrbPol_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GxyzHistoryIn: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GxyzHistoryR: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut His_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut atom_Fixed_XYZ: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Cell_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut InitN_USpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut InitN_DSpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut InitMagneticMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Angle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Angle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut InitAngle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut InitAngle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Angle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Angle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OrbitalMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Constraint_SpinAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut InitAngle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut InitAngle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Orbital_Moment_XYZ: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Constraint_OrbitalAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut WhatSpecies: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GridN_Atom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NormK: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Core_Charge: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut TGN_EH0: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut dv_EH0: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Num_Mesh_VPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Num_Mesh_PAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Total_VPS_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Num_RVPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_PAO_LMAX: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_PAO_Mul: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_WhatAtom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Total_NO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Total_CNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ONAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut natn_onan: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Arho_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Arho_EH0_Orb: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wt_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ratv: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_PAO_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_PAO_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Atomic_Den: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Atomic_Den2: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_PAO_RWF: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_RF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_VPS_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_VPS_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Vna: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_VH_Atom: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Atomic_PCC: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_VNL: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_VNLE: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_VPS_List: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_NLRF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GListTAtoms1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GListTAtoms2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CellListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MGridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Density_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Density_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Density_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ADensity_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut PCCDensity_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut PCCDensity_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vxc_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vxc_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vxc_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut RefVxc_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut RefVxc_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut VNA_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut VNA_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut VEF_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut VEF_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut dVHart_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut dVHart_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut dVHart_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Density_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vpot_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vpot_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ReVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ImVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Residual_ReVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Residual_ImVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(crate) static mut COrbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(crate) static mut Orbs_Grid_FNAN: *mut *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(crate) static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNOs_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNO_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Guiding_AO: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_file_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_file_MOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Coef: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_CWF_MOs_Group: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Guiding_MOs: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Charge: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Energy: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntH0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iHCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLP_L: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLP_p: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLP_CH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut HisH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut HisH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ResidualH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ResidualH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut H_Hub: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iHNL0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntDS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut H_Zeeman_NCO: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Partial_DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DM_onsite: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut v_eff: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NC_OcpN: *mut *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut NC_v_eff: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut ResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut PDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut S12: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NumOLG: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut RNUM: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut RNUM2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut RMI1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut RMI2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NE_T_k_op: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut HOMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut LUMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Specified_Num: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Trans_Orbital: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_OpenCore_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_Spe2Ban: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Bulk_Num_HOMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Bulk_Num_LUMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Bulk_HOMO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CntCoes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntCoes_Species: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntOrb_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut EV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut IEV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut VPS_j_dependency: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Projector_VNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut VNA_proj_ene: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_VNA_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_CrudeVNA_Bessel: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Spe_ProductRF_Bessel:
            *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(crate) static mut CntDS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(crate) static mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntHVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CntHVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Krylov_U: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut First_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Second_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut EC_matrix: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut rlmax_EC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut rlmax_EC2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EKC_core_size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut scale_rc_EKC: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut InvHessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Hessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DecEkin: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DecEv: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DecEcon: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DecEscc: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DecEvdw: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut empty_occupation_spin: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut empty_occupation_orbital: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut QAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNAO1_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut QAO2_coes: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut pre_spin_moment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut H_XMCD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut GL_Abscissae: [::core::ffi::c_double; (super::GL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(crate) static mut FineGL_Abscissae:
            [::core::ffi::c_double; (super::FineGL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(crate) static mut CoarseGL_Abscissae:
            [::core::ffi::c_double; (super::CoarseGL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(crate) static mut GL_NormK: [::core::ffi::c_double; (super::GL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut Atom_Symbol: [[::core::ffi::c_char; 4]; super::YOUSO14 as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut Atom_Weight: [::core::ffi::c_double; super::YOUSO14 as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_applied_pressure_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(crate) static mut Number_of_Electrons_Species_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Number_of_Electrons_Species: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Grid_Origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut dipole_moment: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(crate) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(crate) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_EvsLattice_Step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(crate) static mut MD_OutABC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Comp2Real: [[[dcomplex; (2 * (super::YOUSO36 + 1) + 1) as usize];
            (2 * (super::YOUSO36 + 1) + 1) as usize];
            (super::YOUSO36 + 1) as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut PresW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut TempTol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NPT_WV_F0: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut LatticeRestriction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(crate) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(crate) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CntOrb_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut List_YOUSO: [::core::ffi::c_int; super::NYOUSO as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NEB_Num_Images: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NEB_Spring_Const: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut empty_states_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CompTime: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(crate) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(crate) static mut filename: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut ref_diff_charge_filename:
            [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut restart_filename: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut DFT_DATA_PATH: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut Oopt_NormD: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(crate) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(crate) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Constraint_NCS_V: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(crate) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(crate) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut xanes_gs_file: [::core::ffi::c_char; super::YOUSO10 as usize];
    }
    unsafe extern "C" {
        pub(crate) static mut xanes_gs_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut xanes_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut HOMO_XANES: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(crate) static mut ChemP_XANES: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(crate) static mut xanes_energy_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut xmcd_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut cal_partial_charge: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ene_win_partial_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Band_UnitCell: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut DosGauss_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Dos_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DosGauss_Num_Mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DosGauss_Width: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Dos_Erange: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(crate) static mut Dos_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(crate) static mut fermisurfer_output: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut E_Field: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EGAC_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut fGD_EGAC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(crate) static mut MPI_spawn_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MPI_spawn_stream: *mut FILE;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Func_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Func_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Outer_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Outer_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Inner_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Inner_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Initial_Guess: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Num_Kinds_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Wannier_Template_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_MaxShells: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Minimizing_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_ProSpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_ProName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Dis_SCF_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Min_Scheme: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Euler_Rotation_Angle: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_RotMat_for_Real_Func:
            *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Select_Matrix: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier_Projector_Hybridize_Matrix:
            *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_disentangling_Erange_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_disentangling_Erange_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_disentangling_smearing_kBT0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_disentangling_smearing_kBT1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CWF_disentangling_smearing_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier90_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Wannier90_CWF_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut B_cut: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(crate) static mut NPROCS_ID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Comm_World1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NPROCS_WD1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Comm_World_StartID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MPI_CommWD1_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(crate) static mut myworld1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NPROCS_ID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Comm_World2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NPROCS_WD2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Comm_World_StartID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MPI_CommWD2_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(crate) static mut myworld2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_only: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_NBO_FCenter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_FCenter: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_NHOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NHO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_SmallCell_Switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_Occ_or_Ryd: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut NBO_SmallCellFrac: [[::core::ffi::c_double; 3]; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut NAO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut G2ID: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Species_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_Snd_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_Rcv_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut S_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_MAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Snd_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Rcv_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Pro_Snd_GAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Pro_Snd_MAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Pro_Snd_LAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Pro_Snd_LAtom2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Snd_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Snd_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Rcv_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Snd_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Rcv_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Snd_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Rcv_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Snd_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Snd_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Rcv_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Rcv_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Snd_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Index_Rcv_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ID_NN_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut GP_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut time_per_atom: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Snd_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Rcv_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Snd_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Rcv_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Snd_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Max_Num_Rcv_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ESM_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ESM_direction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut iESM: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(crate) static mut V_ESM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ESM_wall_height: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut ESM_buffer_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Arti_Force: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Arti_Grad: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut dftD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut unit_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut maxn_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut rcut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut beta_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut scal6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut C6_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut RvdW_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut C6ij_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut Rsum_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut version_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut DFTD3_damp_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut a1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut r2r4_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut r2r4ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut cncut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut maxcn_dftD: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut C6ab_dftD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut rcov_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut rcovab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_abc: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_origin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_mapN2n: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_lbound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_electronic_band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_nkpts: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut unfold_kpoint_name: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut UnfoldBand_path_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut UnfoldBand_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut UnfoldBand_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut UnfoldBand_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut UnfoldBand_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(crate) static mut flag_unfold_origin: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut desc_CWF5: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(crate) static mut scf_convergence_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut Global_Cnt_kind: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_freq_grid_number: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_max_unoccupied_state: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_analysis_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_Shift_ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_approach: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut CDDF_printk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(crate) static mut OLPpox: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLPpoy: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLPpoz: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLP_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLPpox_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLPpoy_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut OLPpoz_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut MME_allorb: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(crate) static mut g_exx: *mut EXX_t;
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
pub struct EXX_Struct {
    _private: [u8; 0],
}

// Original OpenMX integer macros used by the proven array bounds.
pub const CoarseGL_Mesh: ::core::ffi::c_int = 150;
pub const FineGL_Mesh: ::core::ffi::c_int = 1500;
pub const GL_Mesh: ::core::ffi::c_int = 300;
pub const NYOUSO: ::core::ffi::c_int = 60;
pub const YOUSO10: ::core::ffi::c_int = 500;
pub const YOUSO14: ::core::ffi::c_int = 104;
pub const YOUSO36: ::core::ffi::c_int = 14;
const _: ::core::ffi::c_int = self::CoarseGL_Mesh;
const _: [(); 150] = [(); self::CoarseGL_Mesh as usize];
const _: ::core::ffi::c_int = self::FineGL_Mesh;
const _: [(); 1500] = [(); self::FineGL_Mesh as usize];
const _: ::core::ffi::c_int = self::GL_Mesh;
const _: [(); 300] = [(); self::GL_Mesh as usize];
const _: ::core::ffi::c_int = self::NYOUSO;
const _: [(); 60] = [(); self::NYOUSO as usize];
const _: ::core::ffi::c_int = self::YOUSO10;
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: ::core::ffi::c_int = self::YOUSO14;
const _: [(); 104] = [(); self::YOUSO14 as usize];
const _: ::core::ffi::c_int = self::YOUSO36;
const _: [(); 14] = [(); self::YOUSO36 as usize];
const _: [(); 302] = [(); (self::GL_Mesh + 2) as usize];
const _: [(); 1502] = [(); (self::FineGL_Mesh + 2) as usize];
const _: [(); 152] = [(); (self::CoarseGL_Mesh + 2) as usize];
const _: [(); 302] = [(); (self::GL_Mesh + 2) as usize];
const _: [(); 104] = [(); self::YOUSO14 as usize];
const _: [(); 104] = [(); self::YOUSO14 as usize];
const _: [(); 15] = [(); (self::YOUSO36 + 1) as usize];
const _: [(); 31] = [(); (2 * (self::YOUSO36 + 1) + 1) as usize];
const _: [(); 31] = [(); (2 * (self::YOUSO36 + 1) + 1) as usize];
const _: [(); 60] = [(); self::NYOUSO as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
const _: [(); 500] = [(); self::YOUSO10 as usize];
