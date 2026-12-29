// Original source: source/Set_ProExpn_VNA.c.
// /**********************************************************************
//   Set_ProExpn_VNA.c:
//
//      Set_ProExpn_VNA.c is a subroutine to calculate matrix elements and
//      the derivatives of VNA projector expansion in the momentum space.
//
//   Log of Set_ProExpn_VNA.c:
//
//      8/Apr/2004  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
pub const GL_Mesh: ::core::ffi::c_int = 300 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_FLOAT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_float).cast();
pub const MPI_Type_DS_VNA: MPI_Datatype = MPI_FLOAT;
#[no_mangle]
pub unsafe extern "C" fn Set_ProExpn_VNA(
    mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double,
    mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA,
) -> ::core::ffi::c_double {
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    time1 = Set_ProExpn(HVNA, DS_VNA);
    time2 = Set_VNA2(HVNA, HVNA2);
    time3 = Set_VNA3(CGlobals::HVNA3);
    if measure_time != 0 {
        'port_c_scope_11447: {
            printf(
                b"Time Set_ProExpn=%7.3f Set_VNA2=%7.3f Set_VNA3=%7.3f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                time1,
                time2,
                time3,
            );
        }
    }

    return time1 + time2 + time3;
}
unsafe extern "C" fn Set_ProExpn(
    mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double,
    mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut L2: ::core::ffi::c_int = 0;
    let mut L3: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut Ls: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut jg0: ::core::ffi::c_int = 0;
    let mut Mj_AN0: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut L1: ::core::ffi::c_int = 0;
    let mut GL: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut Original_Mc_AN: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut size_SumNL0: ::core::ffi::c_int = 0;
    let mut size_TmpNL: ::core::ffi::c_int = 0;
    let mut Mc_AN2: ::core::ffi::c_int = 0;
    let mut Gc_AN2: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut Snd_DS_VNA_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_DS_VNA_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut kmin: ::core::ffi::c_double = 0.;
    let mut kmax: ::core::ffi::c_double = 0.;
    let mut Sk: ::core::ffi::c_double = 0.;
    let mut Dk: ::core::ffi::c_double = 0.;
    let mut Normk: ::core::ffi::c_double = 0.;
    let mut dmp: ::core::ffi::c_double = 0.;
    let mut tmp_array: *mut Type_DS_VNA = ::core::ptr::null_mut::<Type_DS_VNA>();
    let mut tmp_array2: *mut Type_DS_VNA = ::core::ptr::null_mut::<Type_DS_VNA>();
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut tmp5: ::core::ffi::c_double = 0.;
    let mut tmp10: ::core::ffi::c_double = 0.;
    let mut Bessel_Pro00: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut Bessel_Pro01: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut ene: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut h: ::core::ffi::c_double = 0.;
    let mut coe0: ::core::ffi::c_double = 0.;
    let mut sj: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sjp: ::core::ffi::c_double = 0.;
    let mut syp: ::core::ffi::c_double = 0.;
    let mut rcutA: ::core::ffi::c_double = 0.;
    let mut rcutB: ::core::ffi::c_double = 0.;
    let mut rcut: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut VNA_List: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut VNA_List2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Num_RVNA: ::core::ffi::c_int = 0;
    let mut NLH: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut time0: ::core::ffi::c_double = 0.;
    let time1 = ::core::cell::UnsafeCell::new(0.0f64);
    let time2 = ::core::cell::UnsafeCell::new(0.0f64);
    let time3 = ::core::cell::UnsafeCell::new(0.0f64);
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut sum0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum2: dcomplex = dcomplex { r: 0., i: 0. };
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
    dtime(&raw mut TStime);
    Num_RVNA = CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize]
        * (CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int);
    Snd_DS_VNA_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_DS_VNA_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    VNA_List = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize]
                * (CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 2 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    VNA_List2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize]
                * (CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 2 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    Bessel_Pro00 = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24955: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_34520: {
                let fresh52 = &raw mut *Bessel_Pro00.offset(spe as isize);
                *fresh52 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::Spe_MaxL_Basis.offset(spe as isize)
                                + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_34522: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                        'port_c_scope_34526: {
                            let fresh53 =
                                &raw mut *(*Bessel_Pro00.offset(spe as isize)).offset(L0 as isize);
                            *fresh53 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                            .offset(L0 as isize)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_34528: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_34532: {
                                        let fresh54 = &raw mut *(*(*Bessel_Pro00
                                            .offset(spe as isize))
                                        .offset(L0 as isize))
                                        .offset(Mul0 as isize);
                                        *fresh54 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(GL_Mesh as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    Mul0 += 1;
                                }
                            }
                        }
                        L0 += 1;
                    }
                }
            }
            spe += 1;
        }
    }
    Bessel_Pro01 = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24957: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_34385: {
                let fresh55 = &raw mut *Bessel_Pro01.offset(spe as isize);
                *fresh55 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::Spe_MaxL_Basis.offset(spe as isize)
                                + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_34387: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                        'port_c_scope_34391: {
                            let fresh56 =
                                &raw mut *(*Bessel_Pro01.offset(spe as isize)).offset(L0 as isize);
                            *fresh56 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                            .offset(L0 as isize)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_34393: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_34397: {
                                        let fresh57 = &raw mut *(*(*Bessel_Pro01
                                            .offset(spe as isize))
                                        .offset(L0 as isize))
                                        .offset(Mul0 as isize);
                                        *fresh57 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(GL_Mesh as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    Mul0 += 1;
                                }
                            }
                        }
                        L0 += 1;
                    }
                }
            }
            spe += 1;
        }
    }
    size_TmpNL = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (2 as ::core::ffi::c_int
            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int)
        * Num_RVNA
        * (2 as ::core::ffi::c_int * CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize]
            + 1 as ::core::ffi::c_int);
    size_SumNL0 = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (Num_RVNA + 1 as ::core::ffi::c_int);
    if firsttime != 0 {
        'port_c_scope_34203: {
            PrintMemory(
                b"Set_ProExpn_VNA: SumNL0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumNL0 as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: SumNLr0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_SumNL0 as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpNL\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpNLr\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpNLt\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpNLp\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(size_TmpNL as usize)
                    as ::core::ffi::c_long,
                NULL.cast(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }

    if measure_time != 0 {
        'port_c_scope_34181: {
            *time1.get() = 0.0f64;
            *time2.get() = 0.0f64;
            *time3.get() = 0.0f64;
            time4 = 0.0f64;
            time5 = 0.0f64;
        }
    }
    L = 0 as ::core::ffi::c_int;
    'port_c_scope_24963: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize] {
            'port_c_scope_34128: {
                'port_c_scope_34129: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                        'port_c_scope_34133: {
                            *VNA_List.offset(L as isize) = i;
                            *VNA_List2.offset(L as isize) = j;
                            L += 1;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    kmin = Radial_kmin;
    kmax = CGlobals::PAO_Nkmax;
    Sk = kmax + kmin;
    Dk = kmax - kmin;
    'port_c_scope_24968: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_33898: {
                'port_c_scope_33899: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                        'port_c_scope_33903: {
                            'port_c_scope_33904: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_33908: {
                                        crate::port_openmp::parallel(&|| {
                                            let mut i: ::core::ffi::c_int = 0;
                                            let mut Normk: ::core::ffi::c_double = 0.;
                                            let mut tmp10: ::core::ffi::c_double = 0.;
                                            'port_c_scope_33909: {
                                                let mut OMPID: ::core::ffi::c_int = 0;
                                                let mut Nthrds: ::core::ffi::c_int = 0;
                                                let mut Nprocs: ::core::ffi::c_int = 0;
                                                OMPID = omp_get_thread_num();
                                                Nthrds = omp_get_num_threads();
                                                Nprocs = omp_get_num_procs();
                                                'port_c_scope_33914: {
                                                    i = OMPID * GL_Mesh / Nthrds;
                                                    while i
                                                        < (OMPID + 1 as ::core::ffi::c_int)
                                                            * GL_Mesh
                                                            / Nthrds
                                                    {
                                                        'port_c_scope_33918: {
                                                            Normk = CGlobals::GL_NormK[i as usize];
                                                            tmp10 = 0.50f64
                                                                * Dk
                                                                * CGlobals::GL_Weight[i as usize]
                                                                * Normk
                                                                * Normk;
                                                            *(*(*(*Bessel_Pro00
                                                                .offset(spe as isize))
                                                            .offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                            .offset(i as isize) =
                                                                RF_BesselF(spe, L0, Mul0, Normk)
                                                                    * tmp10;
                                                            *(*(*(*Bessel_Pro01
                                                                .offset(spe as isize))
                                                            .offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                            .offset(i as isize) =
                                                                *(*(*(*Bessel_Pro00
                                                                    .offset(spe as isize))
                                                                .offset(L0 as isize))
                                                                .offset(Mul0 as isize))
                                                                .offset(i as isize)
                                                                    * Normk;
                                                        }
                                                        i += 1;
                                                    }
                                                }

                                                crate::port_openmp_next::flush();
                                            }
                                        });
                                    }
                                    Mul0 += 1;
                                }
                            }
                        }
                        L0 += 1;
                    }
                }
            }
            spe += 1;
        }
    }
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_24970: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_33854: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_33856: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_33860: {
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
    'port_c_scope_24974: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_33764: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_33766: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_33770: {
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
    crate::port_openmp::parallel(&|| 'port_c_scope_24975: {
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut l: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut num0: ::core::ffi::c_int = 0;
        let mut num1: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut Rnh: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut L0: ::core::ffi::c_int = 0;
        let mut Mul0: ::core::ffi::c_int = 0;
        let mut L: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut M0: ::core::ffi::c_int = 0;
        let mut M1: ::core::ffi::c_int = 0;
        let mut LL: ::core::ffi::c_int = 0;
        let mut Mul1: ::core::ffi::c_int = 0;
        let mut Ls: ::core::ffi::c_int = 0;
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Nloop: ::core::ffi::c_int = 0;
        let mut Lmax: ::core::ffi::c_int = 0;
        let mut Lmax_Four_Int: ::core::ffi::c_int = 0;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut rcutA: ::core::ffi::c_double = 0.;
        let mut rcutB: ::core::ffi::c_double = 0.;
        let mut rcut: ::core::ffi::c_double = 0.;
        let mut dx: ::core::ffi::c_double = 0.;
        let mut dy: ::core::ffi::c_double = 0.;
        let mut dz: ::core::ffi::c_double = 0.;
        let mut kmin: ::core::ffi::c_double = 0.;
        let mut kmax: ::core::ffi::c_double = 0.;
        let mut Sk: ::core::ffi::c_double = 0.;
        let mut Dk: ::core::ffi::c_double = 0.;
        let mut gant: ::core::ffi::c_double = 0.;
        let mut SH: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHt: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHp: [::core::ffi::c_double; 2] = [0.; 2];
        let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
        let mut r: ::core::ffi::c_double = 0.;
        let mut theta: ::core::ffi::c_double = 0.;
        let mut phi: ::core::ffi::c_double = 0.;
        let mut Normk: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp2: ::core::ffi::c_double = 0.;
        let mut siT: ::core::ffi::c_double = 0.;
        let mut coT: ::core::ffi::c_double = 0.;
        let mut siP: ::core::ffi::c_double = 0.;
        let mut coP: ::core::ffi::c_double = 0.;
        let mut SumNL0: *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
        let mut SumNLr0: *mut *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
        let mut Bes00: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut Bes01: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut tmp_SphB: [::core::ffi::c_double; 30] = [0.; 30];
        let mut tmp_SphBp: [::core::ffi::c_double; 30] = [0.; 30];
        let mut SphB: [[::core::ffi::c_double; GL_Mesh as usize]; 30] =
            [[0.; GL_Mesh as usize]; 30];
        let mut SphBp: [[::core::ffi::c_double; GL_Mesh as usize]; 30] =
            [[0.; GL_Mesh as usize]; 30];
        let mut stime: ::core::ffi::c_double = 0.;
        let mut etime: ::core::ffi::c_double = 0.;
        let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumNL0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumNLr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumNLt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumNLp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Cpow: dcomplex = dcomplex { r: 0., i: 0. };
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
        'port_c_scope_27775: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_33566: {
                    let fresh58 = &raw mut *TmpNL.offset(i as isize);
                    *fresh58 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_33568: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_33572: {
                                let fresh59 =
                                    &raw mut *(*TmpNL.offset(i as isize)).offset(j as isize);
                                *fresh59 = malloc(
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
                                'port_c_scope_33574: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_33578: {
                                            let fresh60 = &raw mut *(*(*TmpNL.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh60 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(Num_RVNA as size_t),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_33580: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_33584: {
                                                        let fresh61 = &raw mut *(*(*(*TmpNL
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh61 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[35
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
        'port_c_scope_27777: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_33368: {
                    let fresh62 = &raw mut *TmpNLr.offset(i as isize);
                    *fresh62 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_33370: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_33374: {
                                let fresh63 =
                                    &raw mut *(*TmpNLr.offset(i as isize)).offset(j as isize);
                                *fresh63 = malloc(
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
                                'port_c_scope_33376: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_33380: {
                                            let fresh64 = &raw mut *(*(*TmpNLr.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh64 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(Num_RVNA as size_t),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_33382: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_33386: {
                                                        let fresh65 = &raw mut *(*(*(*TmpNLr
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh65 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[35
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
        'port_c_scope_27779: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_33170: {
                    let fresh66 = &raw mut *TmpNLt.offset(i as isize);
                    *fresh66 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_33172: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_33176: {
                                let fresh67 =
                                    &raw mut *(*TmpNLt.offset(i as isize)).offset(j as isize);
                                *fresh67 = malloc(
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
                                'port_c_scope_33178: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_33182: {
                                            let fresh68 = &raw mut *(*(*TmpNLt.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh68 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(Num_RVNA as size_t),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_33184: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_33188: {
                                                        let fresh69 = &raw mut *(*(*(*TmpNLt
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh69 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[35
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
        'port_c_scope_27781: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_32972: {
                    let fresh70 = &raw mut *TmpNLp.offset(i as isize);
                    *fresh70 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut *mut *mut dcomplex;
                    'port_c_scope_32974: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_32978: {
                                let fresh71 =
                                    &raw mut *(*TmpNLp.offset(i as isize)).offset(j as isize);
                                *fresh71 = malloc(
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
                                'port_c_scope_32980: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_32984: {
                                            let fresh72 = &raw mut *(*(*TmpNLp.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh72 = malloc(
                                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                    .wrapping_mul(Num_RVNA as size_t),
                                            )
                                                as *mut *mut dcomplex;
                                            'port_c_scope_32986: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_32990: {
                                                        let fresh73 = &raw mut *(*(*(*TmpNLp
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh73 = malloc(
                                                            (::core::mem::size_of::<dcomplex>()
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::List_YOUSO[35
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
        'port_c_scope_27783: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_32882: {
                    let fresh74 = &raw mut *SumNL0.offset(i as isize);
                    *fresh74 = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_32884: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_32888: {
                                let fresh75 =
                                    &raw mut *(*SumNL0.offset(i as isize)).offset(j as isize);
                                *fresh75 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(Num_RVNA as size_t),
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
        'port_c_scope_27785: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_32792: {
                    let fresh76 = &raw mut *SumNLr0.offset(i as isize);
                    *fresh76 = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_32794: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_32798: {
                                let fresh77 =
                                    &raw mut *(*SumNLr0.offset(i as isize)).offset(j as isize);
                                *fresh77 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(Num_RVNA as size_t),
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
        'port_c_scope_27787: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_32723: {
                    let fresh78 = &raw mut *CmatNL0.offset(i as isize);
                    *fresh78 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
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
        'port_c_scope_27789: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_32654: {
                    let fresh79 = &raw mut *CmatNLr.offset(i as isize);
                    *fresh79 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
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
        'port_c_scope_27791: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_32585: {
                    let fresh80 = &raw mut *CmatNLt.offset(i as isize);
                    *fresh80 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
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
        'port_c_scope_27793: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_32516: {
                    let fresh81 = &raw mut *CmatNLp.offset(i as isize);
                    *fresh81 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        Bes00 = malloc(
            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                .wrapping_mul(GL_Mesh as size_t),
        ) as *mut ::core::ffi::c_double;
        Bes01 = malloc(
            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                .wrapping_mul(GL_Mesh as size_t),
        ) as *mut ::core::ffi::c_double;
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_27799: {
            Nloop = OMPID * OneD_Nloop / Nthrds;
            while Nloop < (OMPID + 1 as ::core::ffi::c_int) * OneD_Nloop / Nthrds {
                'port_c_scope_28725: {
                    dtime(&raw mut Stime_atom);
                    Mc_AN = *OneD2Mc_AN.offset(Nloop as isize);
                    h_AN = *OneD2h_AN.offset(Nloop as isize);
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    rcutA = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                    Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                    rcutB = *CGlobals::Spe_Atom_Cut1.offset(Hwan as isize);
                    rcut = rcutA + rcutB;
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
                    kmin = Radial_kmin;
                    kmax = CGlobals::PAO_Nkmax;
                    Sk = kmax + kmin;
                    Dk = kmax - kmin;
                    'port_c_scope_28753: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_31938: {
                                'port_c_scope_31939: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_31943: {
                                            'port_c_scope_31944: {
                                                L = 0 as ::core::ffi::c_int;
                                                while L < Num_RVNA {
                                                    'port_c_scope_31948: {
                                                        L1 = *VNA_List.offset(L as isize);
                                                        'port_c_scope_31950: {
                                                            M0 = -L0;
                                                            while M0 <= L0 {
                                                                'port_c_scope_31954: {
                                                                    'port_c_scope_31955: {
                                                                        M1 = -L1;
                                                                        while M1 <= L1 {
                                                                            'port_c_scope_31959: {
                                                                                *(*(*(*(*TmpNL.offset(L0 as isize))
                                                                                    .offset(Mul0 as isize))
                                                                                    .offset((L0 + M0) as isize))
                                                                                    .offset(L as isize))
                                                                                    .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                *(*(*(*(*TmpNLr.offset(L0 as isize))
                                                                                    .offset(Mul0 as isize))
                                                                                    .offset((L0 + M0) as isize))
                                                                                    .offset(L as isize))
                                                                                    .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                *(*(*(*(*TmpNLt.offset(L0 as isize))
                                                                                    .offset(Mul0 as isize))
                                                                                    .offset((L0 + M0) as isize))
                                                                                    .offset(L as isize))
                                                                                    .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                *(*(*(*(*TmpNLp.offset(L0 as isize))
                                                                                    .offset(Mul0 as isize))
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
                    'port_c_scope_28755: {
                        L = 0 as ::core::ffi::c_int;
                        while L < Num_RVNA {
                            'port_c_scope_31903: {
                                if Lmax < *VNA_List.offset(L as isize) {
                                    Lmax = *VNA_List.offset(L as isize);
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
                    'port_c_scope_28757: {
                        i = 0 as ::core::ffi::c_int;
                        while i < GL_Mesh {
                            'port_c_scope_31790: {
                                Normk = CGlobals::GL_NormK[i as usize];
                                Spherical_Bessel2(
                                    Normk * r,
                                    Lmax_Four_Int,
                                    &raw mut tmp_SphB as *mut ::core::ffi::c_double,
                                    &raw mut tmp_SphBp as *mut ::core::ffi::c_double,
                                );
                                'port_c_scope_31793: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL <= Lmax_Four_Int {
                                        'port_c_scope_31797: {
                                            SphB[LL as usize][i as usize] = tmp_SphB[LL as usize];
                                            SphBp[LL as usize][i as usize] = tmp_SphBp[LL as usize];
                                        }
                                        LL += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }

                    'port_c_scope_28758: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL <= Lmax_Four_Int {
                            'port_c_scope_30622: {
                                'port_c_scope_30623: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                                        'port_c_scope_31699: {
                                            'port_c_scope_31700: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(Cwan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_31704: {
                                                        'port_c_scope_31705: {
                                                            L = 0 as ::core::ffi::c_int;
                                                            while L < Num_RVNA {
                                                                'port_c_scope_31709: {
                                                                    *(*(*SumNL0
                                                                        .offset(L0 as isize))
                                                                    .offset(Mul0 as isize))
                                                                    .offset(L as isize) = 0.0f64;
                                                                    *(*(*SumNLr0
                                                                        .offset(L0 as isize))
                                                                    .offset(Mul0 as isize))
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

                                if measure_time != 0 {
                                    dtime(&raw mut stime);
                                }
                                'port_c_scope_30625: {
                                    L0 = 0 as ::core::ffi::c_int;
                                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                                        'port_c_scope_31414: {
                                            'port_c_scope_31415: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(Cwan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_31419: {
                                                        'port_c_scope_31420: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < GL_Mesh {
                                                                'port_c_scope_31576: {
                                                                    *Bes00.offset(i as isize) =
                                                                        *(*(*(*Bessel_Pro00
                                                                            .offset(
                                                                                Cwan as isize,
                                                                            ))
                                                                        .offset(L0 as isize))
                                                                        .offset(Mul0 as isize))
                                                                        .offset(i as isize)
                                                                            * SphB[LL as usize]
                                                                                [i as usize];
                                                                    *Bes01.offset(i as isize) =
                                                                        *(*(*(*Bessel_Pro01
                                                                            .offset(
                                                                                Cwan as isize,
                                                                            ))
                                                                        .offset(L0 as isize))
                                                                        .offset(Mul0 as isize))
                                                                        .offset(i as isize)
                                                                            * SphBp[LL as usize]
                                                                                [i as usize];
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        L = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_31422: {
                                                            L1 = 0 as ::core::ffi::c_int;
                                                            while L1
                                                                <= CGlobals::List_YOUSO[35
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                            {
                                                                'port_c_scope_31426: {
                                                                    'port_c_scope_31427: {
                                                                        Mul1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while Mul1 < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize]
                                                                        {
                                                                            'port_c_scope_31431: {
                                                                                tmp1 = 0.0f64;
                                                                                tmp2 = 0.0f64;
                                                                                'port_c_scope_31434: {
                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                    while i < GL_Mesh {
                                                                                        'port_c_scope_31476: {
                                                                                            tmp1
                                                                                                += *Bes00.offset(i as isize)
                                                                                                    * *(*(*(*CGlobals::Spe_VNA_Bessel.offset(Hwan as isize))
                                                                                                        .offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset(i as isize);
                                                                                            tmp2
                                                                                                += *Bes01.offset(i as isize)
                                                                                                    * *(*(*(*CGlobals::Spe_VNA_Bessel.offset(Hwan as isize))
                                                                                                        .offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset(i as isize);
                                                                                        }
                                                                                        i += 1;
                                                                                    }
                                                                                }
                                                                                *(*(*SumNL0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L as isize) = tmp1;
                                                                                *(*(*SumNLr0.offset(L0 as isize)).offset(Mul0 as isize))
                                                                                    .offset(L as isize) = tmp2;
                                                                                L += 1;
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

                                if measure_time != 0 && OMPID == 0 as ::core::ffi::c_int {
                                    'port_c_scope_31391: {
                                        dtime(&raw mut etime);
                                        *time1.get() += etime - stime;
                                    }
                                }
                                if h_AN == 0 as ::core::ffi::c_int {
                                    'port_c_scope_31319: {
                                        'port_c_scope_31320: {
                                            L0 = 0 as ::core::ffi::c_int;
                                            while L0
                                                <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize)
                                            {
                                                'port_c_scope_31324: {
                                                    'port_c_scope_31325: {
                                                        Mul0 = 0 as ::core::ffi::c_int;
                                                        while Mul0
                                                            < *(*CGlobals::Spe_Num_Basis
                                                                .offset(Cwan as isize))
                                                            .offset(L0 as isize)
                                                        {
                                                            'port_c_scope_31329: {
                                                                'port_c_scope_31330: {
                                                                    L = 0 as ::core::ffi::c_int;
                                                                    while L < Num_RVNA {
                                                                        'port_c_scope_31334: {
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
                                if measure_time != 0 && OMPID == 0 as ::core::ffi::c_int {
                                    dtime(&raw mut stime);
                                }
                                'port_c_scope_30629: {
                                    m = -LL;
                                    while m <= LL {
                                        'port_c_scope_30655: {
                                            ComplexSH(
                                                LL,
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
                                            'port_c_scope_30663: {
                                                L0 = 0 as ::core::ffi::c_int;
                                                while L0
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_30667: {
                                                        'port_c_scope_30668: {
                                                            Mul0 = 0 as ::core::ffi::c_int;
                                                            while Mul0
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_30672: {
                                                                    'port_c_scope_30673: {
                                                                        L = 0 as ::core::ffi::c_int;
                                                                        while L < Num_RVNA {
                                                                            'port_c_scope_30677: {
                                                                                L1 = *VNA_List
                                                                                    .offset(
                                                                                        L as isize,
                                                                                    );
                                                                                Ls = -L0 + L1 + LL;
                                                                                if abs(L1 - LL)
                                                                                    <= L0
                                                                                    && L0 <= L1 + LL
                                                                                {
                                                                                    'port_c_scope_30682: {
                                                                                        Cpow = Im_pow(-(1 as ::core::ffi::c_int), Ls);
                                                                                        CY1 = Cmul(
                                                                                            Cpow,
                                                                                            CY,
                                                                                        );
                                                                                        CYt1 = Cmul(
                                                                                            Cpow,
                                                                                            CYt,
                                                                                        );
                                                                                        CYp1 = Cmul(
                                                                                            Cpow,
                                                                                            CYp,
                                                                                        );
                                                                                        'port_c_scope_30687: {
                                                                                            M0 =
                                                                                                -L0;
                                                                                            while M0 <= L0 {
                                                                                                'port_c_scope_30691: {
                                                                                                    M1 = M0 - m;
                                                                                                    if abs(M1) <= L1 {
                                                                                                        'port_c_scope_30695: {
                                                                                                            gant = Gaunt(L0, M0, L1, M1, LL, m);
                                                                                                            tmp2 = gant
                                                                                                                * *(*(*SumNL0.offset(L0 as isize))
                                                                                                                    .offset(Mul0 as isize))
                                                                                                                    .offset(L as isize);
                                                                                                            (*(*(*(*(*TmpNL.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .r += CY1.r * tmp2;
                                                                                                            (*(*(*(*(*TmpNL.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .i += CY1.i * tmp2;
                                                                                                            tmp0 = gant
                                                                                                                * *(*(*SumNLr0.offset(L0 as isize))
                                                                                                                    .offset(Mul0 as isize))
                                                                                                                    .offset(L as isize);
                                                                                                            (*(*(*(*(*TmpNLr.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .r += CY1.r * tmp0;
                                                                                                            (*(*(*(*(*TmpNLr.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .i += CY1.i * tmp0;
                                                                                                            (*(*(*(*(*TmpNLt.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .r += CYt1.r * tmp2;
                                                                                                            (*(*(*(*(*TmpNLt.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .i += CYt1.i * tmp2;
                                                                                                            (*(*(*(*(*TmpNLp.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .r += CYp1.r * tmp2;
                                                                                                            (*(*(*(*(*TmpNLp.offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                .offset(L as isize))
                                                                                                                .offset((L1 + M1) as isize))
                                                                                                                .i += CYp1.i * tmp2;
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
                                if measure_time != 0 && OMPID == 0 as ::core::ffi::c_int {
                                    'port_c_scope_30632: {
                                        dtime(&raw mut etime);
                                        *time2.get() += etime - stime;
                                    }
                                }
                            }
                            LL += 1;
                        }
                    }
                    if measure_time != 0 {
                        dtime(&raw mut stime);
                    }

                    num0 = 0 as ::core::ffi::c_int;
                    'port_c_scope_28761: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_28811: {
                                'port_c_scope_28812: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_28816: {
                                            num1 = 0 as ::core::ffi::c_int;
                                            'port_c_scope_28818: {
                                                L = 0 as ::core::ffi::c_int;
                                                while L < Num_RVNA {
                                                    'port_c_scope_28836: {
                                                        L1 = *VNA_List.offset(L as isize);
                                                        'port_c_scope_28838: {
                                                            M0 = -L0;
                                                            while M0 <= L0 {
                                                                'port_c_scope_30177: {
                                                                    'port_c_scope_30178: {
                                                                        M1 = -L1;
                                                                        while M1 <= L1 {
                                                                            'port_c_scope_30182: {
                                                                                CsumNL0 = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                CsumNLr = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                CsumNLt = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                CsumNLp = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                'port_c_scope_30187: {
                                                                                    k = -L0;
                                                                                    while k <= L0 {
                                                                                        'port_c_scope_30267: {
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
                                                                                *(*CmatNL0
                                                                                    .offset(
                                                                                    (L0 + M0)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (L1 + M1)
                                                                                        as isize,
                                                                                ) = CsumNL0;
                                                                                *(*CmatNLr
                                                                                    .offset(
                                                                                    (L0 + M0)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (L1 + M1)
                                                                                        as isize,
                                                                                ) = CsumNLr;
                                                                                *(*CmatNLt
                                                                                    .offset(
                                                                                    (L0 + M0)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (L1 + M1)
                                                                                        as isize,
                                                                                ) = CsumNLt;
                                                                                *(*CmatNLp
                                                                                    .offset(
                                                                                    (L0 + M0)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (L1 + M1)
                                                                                        as isize,
                                                                                ) = CsumNLp;
                                                                            }
                                                                            M1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                M0 += 1;
                                                            }
                                                        }
                                                        'port_c_scope_28839: {
                                                            M0 = -L0;
                                                            while M0 <= L0 {
                                                                'port_c_scope_28857: {
                                                                    'port_c_scope_28858: {
                                                                        M1 = -L1;
                                                                        while M1 <= L1 {
                                                                            'port_c_scope_28862: {
                                                                                CsumNL0 = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                CsumNLr = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                CsumNLt = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                CsumNLp = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                'port_c_scope_28867: {
                                                                                    k = -L1;
                                                                                    while k <= L1 {
                                                                                        'port_c_scope_29443: {
                                                                                            CsumNL0.r
                                                                                                += (*(*CmatNL0.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .r
                                                                                                    - (*(*CmatNL0.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .i;
                                                                                            CsumNL0.i
                                                                                                += (*(*CmatNL0.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .i
                                                                                                    + (*(*CmatNL0.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .r;
                                                                                            CsumNLr.r
                                                                                                += (*(*CmatNLr.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .r
                                                                                                    - (*(*CmatNLr.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .i;
                                                                                            CsumNLr.i
                                                                                                += (*(*CmatNLr.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .i
                                                                                                    + (*(*CmatNLr.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .r;
                                                                                            CsumNLt.r
                                                                                                += (*(*CmatNLt.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .r
                                                                                                    - (*(*CmatNLt.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .i;
                                                                                            CsumNLt.i
                                                                                                += (*(*CmatNLt.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .i
                                                                                                    + (*(*CmatNLt.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .r;
                                                                                            CsumNLp.r
                                                                                                += (*(*CmatNLp.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .r
                                                                                                    - (*(*CmatNLp.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .i;
                                                                                            CsumNLp.i
                                                                                                += (*(*CmatNLp.offset((L0 + M0) as isize))
                                                                                                    .offset((L1 + k) as isize))
                                                                                                    .r
                                                                                                    * CGlobals::Comp2Real[L1
                                                                                                            as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                        .i
                                                                                                    + (*(*CmatNLp.offset((L0 + M0) as isize))
                                                                                                        .offset((L1 + k) as isize))
                                                                                                        .i
                                                                                                        * CGlobals::Comp2Real[L1
                                                                                                                as usize][(L1 + M1) as usize][(L1 + k) as usize]
                                                                                                            .r;
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*(*(*(*DS_VNA.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset((num0 + L0 + M0) as isize))
                                                                                    .offset((num1 + L1 + M1) as isize) = (8.0f64
                                                                                    * CsumNL0.r as Type_DS_VNA as ::core::ffi::c_double)
                                                                                    as Type_DS_VNA;
                                                                                if h_AN != 0 as ::core::ffi::c_int {
                                                                                    'port_c_scope_28871: {
                                                                                        if fabs(siT) < 10e-14f64 {
                                                                                            'port_c_scope_28987: {
                                                                                                *(*(*(*(*DS_VNA.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset((num0 + L0 + M0) as isize))
                                                                                                    .offset((num1 + L1 + M1) as isize) = (-8.0f64
                                                                                                    * (siT * coP * CsumNLr.r + coT * coP / r * CsumNLt.r)
                                                                                                        as Type_DS_VNA as ::core::ffi::c_double) as Type_DS_VNA;
                                                                                                *(*(*(*(*DS_VNA.offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset((num0 + L0 + M0) as isize))
                                                                                                    .offset((num1 + L1 + M1) as isize) = (-8.0f64
                                                                                                    * (siT * siP * CsumNLr.r + coT * siP / r * CsumNLt.r)
                                                                                                        as Type_DS_VNA as ::core::ffi::c_double) as Type_DS_VNA;
                                                                                                *(*(*(*(*DS_VNA.offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset((num0 + L0 + M0) as isize))
                                                                                                    .offset((num1 + L1 + M1) as isize) = (-8.0f64
                                                                                                    * (coT * CsumNLr.r - siT / r * CsumNLt.r) as Type_DS_VNA
                                                                                                        as ::core::ffi::c_double) as Type_DS_VNA;
                                                                                            }
                                                                                        } else {
                                                                                            'port_c_scope_28988: {
                                                                                                *(*(*(*(*DS_VNA.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset((num0 + L0 + M0) as isize))
                                                                                                    .offset((num1 + L1 + M1) as isize) = (-8.0f64
                                                                                                    * (siT * coP * CsumNLr.r + coT * coP / r * CsumNLt.r
                                                                                                        - siP / siT / r * CsumNLp.r) as Type_DS_VNA
                                                                                                        as ::core::ffi::c_double) as Type_DS_VNA;
                                                                                                *(*(*(*(*DS_VNA.offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset((num0 + L0 + M0) as isize))
                                                                                                    .offset((num1 + L1 + M1) as isize) = (-8.0f64
                                                                                                    * (siT * siP * CsumNLr.r + coT * siP / r * CsumNLt.r
                                                                                                        + coP / siT / r * CsumNLp.r) as Type_DS_VNA
                                                                                                        as ::core::ffi::c_double) as Type_DS_VNA;
                                                                                                *(*(*(*(*DS_VNA.offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset((num0 + L0 + M0) as isize))
                                                                                                    .offset((num1 + L1 + M1) as isize) = (-8.0f64
                                                                                                    * (coT * CsumNLr.r - siT / r * CsumNLt.r) as Type_DS_VNA
                                                                                                        as ::core::ffi::c_double) as Type_DS_VNA;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                    'port_c_scope_28872: {
                                                                                        *(*(*(*(*DS_VNA.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset((num0 + L0 + M0) as isize))
                                                                                            .offset((num1 + L1 + M1) as isize) = 0.0f32;
                                                                                        *(*(*(*(*DS_VNA.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset((num0 + L0 + M0) as isize))
                                                                                            .offset((num1 + L1 + M1) as isize) = 0.0f32;
                                                                                        *(*(*(*(*DS_VNA.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset((num0 + L0 + M0) as isize))
                                                                                            .offset((num1 + L1 + M1) as isize) = 0.0f32;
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
                                                            + 2 as ::core::ffi::c_int * L1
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
                    if measure_time != 0 && OMPID == 0 as ::core::ffi::c_int {
                        'port_c_scope_28785: {
                            dtime(&raw mut etime);
                            *time3.get() += etime - stime;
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
        'port_c_scope_27800: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28691: {
                    free(*CmatNL0.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNL0 as *mut ::core::ffi::c_void);
        'port_c_scope_27802: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28650: {
                    free(*CmatNLr.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNLr as *mut ::core::ffi::c_void);
        'port_c_scope_27804: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28609: {
                    free(*CmatNLt.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNLt as *mut ::core::ffi::c_void);
        'port_c_scope_27806: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28568: {
                    free(*CmatNLp.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatNLp as *mut ::core::ffi::c_void);
        free(Bes00 as *mut ::core::ffi::c_void);
        free(Bes01 as *mut ::core::ffi::c_void);
        'port_c_scope_27810: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28487: {
                    'port_c_scope_28488: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_28503: {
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
        'port_c_scope_27812: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28420: {
                    'port_c_scope_28421: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_28436: {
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
        'port_c_scope_27814: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28274: {
                    'port_c_scope_28275: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_28290: {
                                'port_c_scope_28291: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_28310: {
                                            'port_c_scope_28311: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_28334: {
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
        'port_c_scope_27816: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_28128: {
                    'port_c_scope_28129: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_28144: {
                                'port_c_scope_28145: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_28164: {
                                            'port_c_scope_28165: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_28188: {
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
        'port_c_scope_27818: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_27982: {
                    'port_c_scope_27983: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_27998: {
                                'port_c_scope_27999: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_28018: {
                                            'port_c_scope_28019: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_28042: {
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
        'port_c_scope_27820: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_27832: {
                    'port_c_scope_27833: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_27849: {
                                'port_c_scope_27850: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_27870: {
                                            'port_c_scope_27871: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < Num_RVNA {
                                                    'port_c_scope_27895: {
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if measure_time != 0 {
        dtime(&raw mut stime);
    }

    NLH = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_24979: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_27682: {
                let fresh82 = &raw mut *NLH.offset(i as isize);
                *fresh82 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_24980: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_27654: {
                *CGlobals::F_Snd_Num_WK.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *CGlobals::F_Rcv_Num_WK.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    loop {
        'port_c_scope_26037: {
            'port_c_scope_26043: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_27341: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_27431: {
                                size1 = 0 as ::core::ffi::c_int;
                                n = *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                Mc_AN =
                                    *(*CGlobals::Snd_MAN.offset(IDS as isize)).offset(n as isize);
                                Gc_AN =
                                    *(*CGlobals::Snd_GAN.offset(IDS as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_27447: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_27483: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 = (CGlobals::List_YOUSO
                                                [35 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                * (CGlobals::List_YOUSO
                                                    [35 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                * CGlobals::List_YOUSO
                                                    [34 as ::core::ffi::c_int as usize];
                                            size1 += tno1 * tno2;
                                        }
                                        h_AN += 1;
                                    }
                                }
                                *Snd_DS_VNA_Size.offset(IDS as isize) = size1;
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
                            'port_c_scope_27432: {
                                *Snd_DS_VNA_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize)
                        {
                            'port_c_scope_27372: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_DS_VNA_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_27373: {
                                *Rcv_DS_VNA_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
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
            'port_c_scope_26044: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_26166: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_27058: {
                                size1 = *Snd_DS_VNA_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<Type_DS_VNA>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                ) as *mut Type_DS_VNA;
                                num = 0 as ::core::ffi::c_int;
                                n = *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                Mc_AN =
                                    *(*CGlobals::Snd_MAN.offset(IDS as isize)).offset(n as isize);
                                Gc_AN =
                                    *(*CGlobals::Snd_GAN.offset(IDS as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_27067: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_27100: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 = (CGlobals::List_YOUSO
                                                [35 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                * (CGlobals::List_YOUSO
                                                    [35 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                * CGlobals::List_YOUSO
                                                    [34 as ::core::ffi::c_int as usize];
                                            'port_c_scope_27104: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno1 {
                                                    'port_c_scope_27108: {
                                                        'port_c_scope_27109: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno2 {
                                                                'port_c_scope_27113: {
                                                                    *tmp_array
                                                                        .offset(num as isize) =
                                                                        *(*(*(*(*DS_VNA.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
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
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut Type_DS_VNA
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    MPI_Type_DS_VNA,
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
                            'port_c_scope_26216: {
                                size2 = *Rcv_DS_VNA_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<Type_DS_VNA>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                ) as *mut Type_DS_VNA;
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut Type_DS_VNA
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    MPI_Type_DS_VNA,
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
                                'port_c_scope_26226: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_26813: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 = (CGlobals::List_YOUSO
                                                [35 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                * (CGlobals::List_YOUSO
                                                    [35 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                * CGlobals::List_YOUSO
                                                    [34 as ::core::ffi::c_int as usize];
                                            'port_c_scope_26817: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno1 {
                                                    'port_c_scope_26821: {
                                                        'port_c_scope_26822: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno2 {
                                                                'port_c_scope_26826: {
                                                                    *(*(*(*(*DS_VNA.offset(0 as ::core::ffi::c_int as isize))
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
                                        h_AN += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                                'port_c_scope_26228: {
                                    Mc_AN = 1 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_26239: {
                                            dtime(&raw mut Stime_atom);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                            rcutA = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                                            n = *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                            jg = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            'port_c_scope_26247: {
                                                j0 = 0 as ::core::ffi::c_int;
                                                while j0 <= fan {
                                                    'port_c_scope_26272: {
                                                        jg0 = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(j0 as isize);
                                                        Mj_AN0 =
                                                            *CGlobals::F_G2M.offset(jg0 as isize);
                                                        po = 0 as ::core::ffi::c_int;
                                                        if Original_Mc_AN == Mj_AN0 {
                                                            'port_c_scope_26688: {
                                                                po = 1 as ::core::ffi::c_int;
                                                                j = j0;
                                                            }
                                                        }
                                                        if po == 1 as ::core::ffi::c_int {
                                                            'port_c_scope_26279: {
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(jg as isize);
                                                                rcutB = *CGlobals::Spe_Atom_Cut1
                                                                    .offset(Hwan as isize);
                                                                rcut = rcutA + rcutB;
                                                                'port_c_scope_26283: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k <= fan {
                                                                        'port_c_scope_26379: {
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
                                                                                'port_c_scope_26385: {
                                                                                    crate::port_openmp::port_parallel_if(*CGlobals::Spe_Total_NO.offset(Cwan as isize) > 8, &|| {
let mut m: ::core::ffi::c_int = 0;
let mut n: ::core::ffi::c_int = 0;
let mut sum: ::core::ffi::c_double = 0.;
let mut L: ::core::ffi::c_int = 0;
let mut L1: ::core::ffi::c_int = 0;
let mut GL: ::core::ffi::c_int = 0;
let mut Mul1: ::core::ffi::c_int = 0;
let mut ene: ::core::ffi::c_double = 0.;
let mut L2: ::core::ffi::c_int = 0;
let mut tmp0: ::core::ffi::c_double = 0.;
let mut L3: ::core::ffi::c_int = 0;
crate::port_openmp::port_for_static((0 as ::core::ffi::c_int) as ::core::ffi::c_long, (*CGlobals::Spe_Total_NO.offset(Cwan as isize)) as ::core::ffi::c_long, 1, |port_first, port_last| {
'port_c_scope_26386: {
                                                                                        m = port_first as ::core::ffi::c_int;
while (m as ::core::ffi::c_long) < port_last {

                                                                                            'port_c_scope_26390: {
                                                                                                'port_c_scope_26391: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                                                                                        'port_c_scope_26395: {
                                                                                                            sum = 0.0f64;
                                                                                                            L = 0 as ::core::ffi::c_int;
                                                                                                            'port_c_scope_26398: {
                                                                                                                L1 = 0 as ::core::ffi::c_int;
                                                                                                                while L1 < Num_RVNA {
                                                                                                                    'port_c_scope_26437: {
                                                                                                                        GL = *VNA_List.offset(L1 as isize);
                                                                                                                        Mul1 = *VNA_List2.offset(L1 as isize);
                                                                                                                        ene = *(*(*CGlobals::VNA_proj_ene.offset(wakg as isize))
                                                                                                                            .offset(GL as isize))
                                                                                                                            .offset(Mul1 as isize);
                                                                                                                        L2 = 2 as ::core::ffi::c_int
                                                                                                                            * *VNA_List.offset(L1 as isize);
                                                                                                                        tmp0 = 0.0f64;
                                                                                                                        'port_c_scope_26443: {
                                                                                                                            L3 = 0 as ::core::ffi::c_int;
                                                                                                                            while L3 <= L2 {
                                                                                                                                'port_c_scope_26457: {
                                                                                                                                    tmp0
                                                                                                                                        += (*(*(*(*(*DS_VNA
                                                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                            .offset(Mc_AN as isize))
                                                                                                                                            .offset(k as isize))
                                                                                                                                            .offset(m as isize))
                                                                                                                                            .offset(L as isize)
                                                                                                                                            * *(*(*(*(*DS_VNA
                                                                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                                .offset((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as isize))
                                                                                                                                                .offset(kl as isize))
                                                                                                                                                .offset(n as isize))
                                                                                                                                                .offset(L as isize)) as ::core::ffi::c_double;
                                                                                                                                    L += 1;
                                                                                                                                }
                                                                                                                                L3 += 1;
                                                                                                                            }
                                                                                                                        }
                                                                                                                        sum += ene * tmp0;
                                                                                                                    }
                                                                                                                    L1 += 1;
                                                                                                                }
                                                                                                            }
                                                                                                            if k == 0 as ::core::ffi::c_int {
                                                                                                                *(*NLH.offset(m as isize)).offset(n as isize) = sum;
                                                                                                            } else {
                                                                                                                *(*NLH.offset(m as isize)).offset(n as isize) += sum;
                                                                                                            }
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
});
});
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
                                                                'port_c_scope_26285: {
                                                                    i1 = 0 as ::core::ffi::c_int;
                                                                    while i1
                                                                        < *CGlobals::Spe_Total_NO
                                                                            .offset(Cwan as isize)
                                                                    {
                                                                        'port_c_scope_26289: {
                                                                            'port_c_scope_26290: {
                                                                                j1 = 0 as ::core::ffi::c_int;
                                                                                while j1 < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                                                                    'port_c_scope_26294: {
                                                                                        *(*(*(*HVNA.offset(Mc_AN as isize)).offset(j as isize))
                                                                                            .offset(i1 as isize))
                                                                                            .offset(j1 as isize) = dmp
                                                                                            * *(*NLH.offset(i1 as isize)).offset(j1 as isize);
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
                                let fresh83 = &raw mut *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                *fresh83 += 1;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_26173: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                                free(tmp_array as *mut ::core::ffi::c_void);
                                let fresh84 = &raw mut *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                *fresh84 += 1;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            po = 0 as ::core::ffi::c_int;
            'port_c_scope_26046: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_26050: {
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
    'port_c_scope_24982: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_26013: {
                free(*NLH.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(NLH as *mut ::core::ffi::c_void);

    if measure_time != 0 {
        'port_c_scope_25988: {
            dtime(&raw mut etime);
            time4 += etime - stime;
        }
    }
    if measure_time != 0 {
        dtime(&raw mut stime);
    }
    crate::port_openmp::parallel(&|| 'port_c_scope_24986: {
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut fan: ::core::ffi::c_int = 0;
        let mut Mj_AN: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut L: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut GL: ::core::ffi::c_int = 0;
        let mut Mul1: ::core::ffi::c_int = 0;
        let mut L2: ::core::ffi::c_int = 0;
        let mut L3: ::core::ffi::c_int = 0;
        let mut i1: ::core::ffi::c_int = 0;
        let mut j1: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut kg: ::core::ffi::c_int = 0;
        let mut wakg: ::core::ffi::c_int = 0;
        let mut kl: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut jg: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        let mut NLH: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut rcutA: ::core::ffi::c_double = 0.;
        let mut rcutB: ::core::ffi::c_double = 0.;
        let mut rcut: ::core::ffi::c_double = 0.;
        let mut sum: ::core::ffi::c_double = 0.;
        let mut ene: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut dmp: ::core::ffi::c_double = 0.;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        NLH = malloc(
            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
        ) as *mut *mut ::core::ffi::c_double;
        'port_c_scope_25329: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                'port_c_scope_25935: {
                    let fresh85 = &raw mut *NLH.offset(i as isize);
                    *fresh85 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut ::core::ffi::c_double;
                }
                i += 1;
            }
        }
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_25333: {
            Mc_AN = OMPID * CGlobals::Matomnum / Nthrds + 1 as ::core::ffi::c_int;
            while Mc_AN
                < (OMPID + 1 as ::core::ffi::c_int) * CGlobals::Matomnum / Nthrds
                    + 1 as ::core::ffi::c_int
            {
                'port_c_scope_25373: {
                    dtime(&raw mut Stime_atom);
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                    rcutA = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                    'port_c_scope_25379: {
                        j = 0 as ::core::ffi::c_int;
                        while j <= fan {
                            'port_c_scope_25404: {
                                jg = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(j as isize);
                                Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                                if Mj_AN <= CGlobals::Matomnum {
                                    'port_c_scope_25409: {
                                        Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                        rcutB = *CGlobals::Spe_Atom_Cut1.offset(Hwan as isize);
                                        rcut = rcutA + rcutB;
                                        'port_c_scope_25413: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= fan {
                                                'port_c_scope_25509: {
                                                    kg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                        .offset(k as isize);
                                                    wakg =
                                                        *CGlobals::WhatSpecies.offset(kg as isize);
                                                    kl = *(*(*CGlobals::RMI1
                                                        .offset(Mc_AN as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize);
                                                    if 0 as ::core::ffi::c_int <= kl {
                                                        'port_c_scope_25515: {
                                                            'port_c_scope_25516: {
                                                                m = 0 as ::core::ffi::c_int;
                                                                while m < *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize)
                                                                {
                                                                    'port_c_scope_25520: {
                                                                        'port_c_scope_25521: {
                                                                            n = 0 as ::core::ffi::c_int;
                                                                            while n
                                                                                < *CGlobals::Spe_Total_NO
                                                                                    .offset(
                                                                                    Hwan as isize,
                                                                                )
                                                                            {
                                                                                'port_c_scope_25525: {
                                                                                    sum = 0.0f64;
                                                                                    L = 0 as ::core::ffi::c_int;
                                                                                    'port_c_scope_25528: {
                                                                                        L1 = 0 as ::core::ffi::c_int;
                                                                                        while L1 < Num_RVNA {
                                                                                            'port_c_scope_25567: {
                                                                                                GL = *VNA_List.offset(L1 as isize);
                                                                                                Mul1 = *VNA_List2.offset(L1 as isize);
                                                                                                ene = *(*(*CGlobals::VNA_proj_ene.offset(wakg as isize))
                                                                                                    .offset(GL as isize))
                                                                                                    .offset(Mul1 as isize);
                                                                                                L2 = 2 as ::core::ffi::c_int
                                                                                                    * *VNA_List.offset(L1 as isize);
                                                                                                tmp0 = 0.0f64;
                                                                                                'port_c_scope_25573: {
                                                                                                    L3 = 0 as ::core::ffi::c_int;
                                                                                                    while L3 <= L2 {
                                                                                                        'port_c_scope_25587: {
                                                                                                            tmp0
                                                                                                                += (*(*(*(*(*DS_VNA
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(k as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(L as isize)
                                                                                                                    * *(*(*(*(*DS_VNA
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj_AN as isize))
                                                                                                                        .offset(kl as isize))
                                                                                                                        .offset(n as isize))
                                                                                                                        .offset(L as isize)) as ::core::ffi::c_double;
                                                                                                            L += 1;
                                                                                                        }
                                                                                                        L3 += 1;
                                                                                                    }
                                                                                                }
                                                                                                sum += ene * tmp0;
                                                                                            }
                                                                                            L1 += 1;
                                                                                        }
                                                                                    }
                                                                                    if k == 0 as ::core::ffi::c_int {
                                                                                        *(*NLH.offset(m as isize)).offset(n as isize) = sum;
                                                                                    } else {
                                                                                        *(*NLH.offset(m as isize)).offset(n as isize)
                                                                                            += sum;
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
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                        dmp = dampingF(
                                            rcut,
                                            *(*CGlobals::Dis.offset(Gc_AN as isize))
                                                .offset(j as isize),
                                        );
                                        'port_c_scope_25415: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1 < *CGlobals::Spe_Total_NO.offset(Cwan as isize)
                                            {
                                                'port_c_scope_25419: {
                                                    'port_c_scope_25420: {
                                                        j1 = 0 as ::core::ffi::c_int;
                                                        while j1
                                                            < *CGlobals::Spe_Total_NO
                                                                .offset(Hwan as isize)
                                                        {
                                                            'port_c_scope_25424: {
                                                                *(*(*(*HVNA
                                                                    .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize) = dmp
                                                                    * *(*NLH.offset(i1 as isize))
                                                                        .offset(j1 as isize);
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
                            }
                            j += 1;
                        }
                    }
                    dtime(&raw mut Etime_atom);
                    *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                }
                Mc_AN += 1;
            }
        }
        'port_c_scope_25334: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                'port_c_scope_25346: {
                    free(*NLH.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(NLH as *mut ::core::ffi::c_void);

        crate::port_openmp_next::flush();
    });
    if measure_time != 0 {
        'port_c_scope_25304: {
            dtime(&raw mut etime);
            time5 += etime - stime;
        }
    }
    if measure_time != 0 {
        'port_c_scope_25269: {
            printf(b"Set_ProExpn_VNA myid=%2d time1=%7.3f time2=%7.3f time3=%7.3f time4=%7.3f time5=%7.3f\n\0" as *const u8 as *const ::core::ffi::c_char, myid,*time1.get(),*time2.get(),*time3.get(),time4,time5);
            fflush(CGlobals::stdout);
        }
    }

    free(Snd_DS_VNA_Size as *mut ::core::ffi::c_void);
    free(Rcv_DS_VNA_Size as *mut ::core::ffi::c_void);
    free(VNA_List as *mut ::core::ffi::c_void);
    free(VNA_List2 as *mut ::core::ffi::c_void);
    'port_c_scope_24993: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_25148: {
                'port_c_scope_25149: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                        'port_c_scope_25164: {
                            'port_c_scope_25165: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_25184: {
                                        free(
                                            *(*(*Bessel_Pro00.offset(spe as isize))
                                                .offset(L0 as isize))
                                            .offset(Mul0 as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    Mul0 += 1;
                                }
                            }
                            free(*(*Bessel_Pro00.offset(spe as isize)).offset(L0 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        L0 += 1;
                    }
                }
                free(*Bessel_Pro00.offset(spe as isize) as *mut ::core::ffi::c_void);
            }
            spe += 1;
        }
    }
    free(Bessel_Pro00 as *mut ::core::ffi::c_void);
    'port_c_scope_24995: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_25043: {
                'port_c_scope_25044: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                        'port_c_scope_25060: {
                            'port_c_scope_25061: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_25081: {
                                        free(
                                            *(*(*Bessel_Pro01.offset(spe as isize))
                                                .offset(L0 as isize))
                                            .offset(Mul0 as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    Mul0 += 1;
                                }
                            }
                            free(*(*Bessel_Pro01.offset(spe as isize)).offset(L0 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        L0 += 1;
                    }
                }
                free(*Bessel_Pro01.offset(spe as isize) as *mut ::core::ffi::c_void);
            }
            spe += 1;
        }
    }
    free(Bessel_Pro01 as *mut ::core::ffi::c_void);
    free(OneD2Mc_AN as *mut ::core::ffi::c_void);
    free(OneD2h_AN as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Set_VNA2(
    mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double,
    mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut L2: ::core::ffi::c_int = 0;
    let mut L3: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut GL: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Ls: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut Lmax: ::core::ffi::c_int = 0;
    let mut size_TmpHNA: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut tmp5: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Num_RVNA: ::core::ffi::c_int = 0;
    let mut OneD_Nloop: ::core::ffi::c_int = 0;
    let mut OneD2Mc_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut OneD2h_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    dtime(&raw mut TStime);
    size_TmpHNA = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (2 as ::core::ffi::c_int
            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int)
        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (2 as ::core::ffi::c_int
            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int);
    if firsttime != 0 {
        'port_c_scope_24729: {
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNA\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNAr\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNAt\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNAp\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_18500: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_24687: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_24689: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_24693: {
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
    'port_c_scope_18504: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_24597: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_24599: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_24603: {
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
    crate::port_openmp::parallel(&|| 'port_c_scope_18505: {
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
        let mut L0: ::core::ffi::c_int = 0;
        let mut Mul0: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut Mul1: ::core::ffi::c_int = 0;
        let mut M0: ::core::ffi::c_int = 0;
        let mut M1: ::core::ffi::c_int = 0;
        let mut LL: ::core::ffi::c_int = 0;
        let mut Lmax_Four_Int: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut l: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut num0: ::core::ffi::c_int = 0;
        let mut num1: ::core::ffi::c_int = 0;
        let mut dx: ::core::ffi::c_double = 0.;
        let mut dy: ::core::ffi::c_double = 0.;
        let mut dz: ::core::ffi::c_double = 0.;
        let mut siT: ::core::ffi::c_double = 0.;
        let mut coT: ::core::ffi::c_double = 0.;
        let mut siP: ::core::ffi::c_double = 0.;
        let mut coP: ::core::ffi::c_double = 0.;
        let mut Normk: ::core::ffi::c_double = 0.;
        let mut kmin: ::core::ffi::c_double = 0.;
        let mut kmax: ::core::ffi::c_double = 0.;
        let mut Sk: ::core::ffi::c_double = 0.;
        let mut Dk: ::core::ffi::c_double = 0.;
        let mut gant: ::core::ffi::c_double = 0.;
        let mut r: ::core::ffi::c_double = 0.;
        let mut theta: ::core::ffi::c_double = 0.;
        let mut phi: ::core::ffi::c_double = 0.;
        let mut SH: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHt: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHp: [::core::ffi::c_double; 2] = [0.; 2];
        let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut sum: ::core::ffi::c_double = 0.;
        let mut sumr: ::core::ffi::c_double = 0.;
        let mut sj: ::core::ffi::c_double = 0.;
        let mut sjp: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp10: ::core::ffi::c_double = 0.;
        let mut SphB: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut SphBp: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut tmp_SphB: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut tmp_SphBp: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut Ctmp0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Cpow: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csum: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csumr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csumt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csump: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumS0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CmatS0: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSr: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSt: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSp: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut TmpHNA: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpHNAr: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpHNAt: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpHNAp: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        TmpHNA = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_18749: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_24329: {
                    let fresh26 = &raw mut *TmpHNA.offset(i as isize);
                    *fresh26 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_24331: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_24335: {
                                let fresh27 =
                                    &raw mut *(*TmpHNA.offset(i as isize)).offset(j as isize);
                                *fresh27 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_24337: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_24341: {
                                            let fresh28 = &raw mut *(*(*TmpHNA.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh28 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_24343: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24347: {
                                                        let fresh29 = &raw mut *(*(*(*TmpHNA
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh29 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_24349: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_24353: {
                                                                    let fresh30 =
                                                                        &raw mut *(*(*(*(*TmpHNA.offset(
                                                                            i as isize,
                                                                        ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh30 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        TmpHNAr = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_18751: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_24065: {
                    let fresh31 = &raw mut *TmpHNAr.offset(i as isize);
                    *fresh31 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_24067: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_24071: {
                                let fresh32 =
                                    &raw mut *(*TmpHNAr.offset(i as isize)).offset(j as isize);
                                *fresh32 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_24073: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_24077: {
                                            let fresh33 = &raw mut *(*(*TmpHNAr
                                                .offset(i as isize))
                                            .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh33 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_24079: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24083: {
                                                        let fresh34 = &raw mut *(*(*(*TmpHNAr
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh34 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_24085: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_24089: {
                                                                    let fresh35 =
                                                                        &raw mut *(*(*(*(*TmpHNAr
                                                                            .offset(
                                                                                i as isize,
                                                                            ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh35 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        TmpHNAt = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_18753: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_23801: {
                    let fresh36 = &raw mut *TmpHNAt.offset(i as isize);
                    *fresh36 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_23803: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_23807: {
                                let fresh37 =
                                    &raw mut *(*TmpHNAt.offset(i as isize)).offset(j as isize);
                                *fresh37 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_23809: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_23813: {
                                            let fresh38 = &raw mut *(*(*TmpHNAt
                                                .offset(i as isize))
                                            .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh38 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_23815: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_23819: {
                                                        let fresh39 = &raw mut *(*(*(*TmpHNAt
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh39 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_23821: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_23825: {
                                                                    let fresh40 =
                                                                        &raw mut *(*(*(*(*TmpHNAt
                                                                            .offset(
                                                                                i as isize,
                                                                            ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh40 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        TmpHNAp = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_18755: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_23537: {
                    let fresh41 = &raw mut *TmpHNAp.offset(i as isize);
                    *fresh41 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_23539: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_23543: {
                                let fresh42 =
                                    &raw mut *(*TmpHNAp.offset(i as isize)).offset(j as isize);
                                *fresh42 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_23545: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_23549: {
                                            let fresh43 = &raw mut *(*(*TmpHNAp
                                                .offset(i as isize))
                                            .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh43 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_23551: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_23555: {
                                                        let fresh44 = &raw mut *(*(*(*TmpHNAp
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh44 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_23557: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_23561: {
                                                                    let fresh45 =
                                                                        &raw mut *(*(*(*(*TmpHNAp
                                                                            .offset(
                                                                                i as isize,
                                                                            ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh45 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        CmatS0 = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_18757: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_23465: {
                    let fresh46 = &raw mut *CmatS0.offset(i as isize);
                    *fresh46 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatSr = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_18759: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_23393: {
                    let fresh47 = &raw mut *CmatSr.offset(i as isize);
                    *fresh47 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatSt = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_18761: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_23321: {
                    let fresh48 = &raw mut *CmatSt.offset(i as isize);
                    *fresh48 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatSp = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_18763: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_23249: {
                    let fresh49 = &raw mut *CmatSp.offset(i as isize);
                    *fresh49 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_18767: {
            Nloop = OMPID * OneD_Nloop / Nthrds;
            while Nloop < (OMPID + 1 as ::core::ffi::c_int) * OneD_Nloop / Nthrds {
                'port_c_scope_19736: {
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
                    kmin = Radial_kmin;
                    kmax = CGlobals::PAO_Nkmax;
                    Sk = kmax + kmin;
                    Dk = kmax - kmin;
                    'port_c_scope_19761: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_22685: {
                                'port_c_scope_22686: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_22690: {
                                            'port_c_scope_22691: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_22695: {
                                                        'port_c_scope_22696: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_22700: {
                                                                    'port_c_scope_22701: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_22705: {
                                                                                'port_c_scope_22706: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_22710: {
                                                                                            *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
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
                    Lmax_Four_Int =
                        2 as ::core::ffi::c_int * *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize);
                    SphB = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_19764: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_22631: {
                                let fresh50 = &raw mut *SphB.offset(LL as isize);
                                *fresh50 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(GL_Mesh as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            LL += 1;
                        }
                    }
                    SphBp = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_19766: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_22587: {
                                let fresh51 = &raw mut *SphBp.offset(LL as isize);
                                *fresh51 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(GL_Mesh as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            LL += 1;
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
                    'port_c_scope_19769: {
                        i = 0 as ::core::ffi::c_int;
                        while i < GL_Mesh {
                            'port_c_scope_22477: {
                                Normk = CGlobals::GL_NormK[i as usize];
                                Spherical_Bessel2(Normk * r, Lmax_Four_Int, tmp_SphB, tmp_SphBp);
                                'port_c_scope_22480: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL <= Lmax_Four_Int {
                                        'port_c_scope_22484: {
                                            *(*SphB.offset(LL as isize)).offset(i as isize) =
                                                *tmp_SphB.offset(LL as isize);
                                            *(*SphBp.offset(LL as isize)).offset(i as isize) =
                                                *tmp_SphBp.offset(LL as isize);
                                        }
                                        LL += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    free(tmp_SphB as *mut ::core::ffi::c_void);
                    free(tmp_SphBp as *mut ::core::ffi::c_void);
                    'port_c_scope_19772: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_21604: {
                                'port_c_scope_21605: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_21609: {
                                            'port_c_scope_21610: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_21614: {
                                                        'port_c_scope_21615: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_21619: {
                                                                    if L0 <= L1 {
                                                                        'port_c_scope_21622: {
                                                                            Lmax_Four_Int = 2 as ::core::ffi::c_int * L1;
                                                                            'port_c_scope_21624: {
                                                                                LL = 0 as ::core::ffi::c_int;
                                                                                while LL
                                                                                    <= Lmax_Four_Int
                                                                                {
                                                                                    'port_c_scope_21628: {
                                                                                        if abs(L1 - LL) <= L0 && L0 <= L1 + LL {
                                                                                            'port_c_scope_21631: {
                                                                                                sum = 0.0f64;
                                                                                                sumr = 0.0f64;
                                                                                                'port_c_scope_21634: {
                                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                                    while i < GL_Mesh {
                                                                                                        'port_c_scope_22218: {
                                                                                                            Normk = CGlobals::GL_NormK[i as usize];
                                                                                                            sj = *(*SphB.offset(LL as isize)).offset(i as isize);
                                                                                                            sjp = *(*SphBp.offset(LL as isize)).offset(i as isize);
                                                                                                            tmp0 = *(*CGlobals::Spe_CrudeVNA_Bessel.offset(Hwan as isize))
                                                                                                                .offset(i as isize);
                                                                                                            tmp1 = *(*(*(*(*(*(*CGlobals::Spe_ProductRF_Bessel
                                                                                                                .offset(Cwan as isize))
                                                                                                                .offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset(L1 as isize))
                                                                                                                .offset(Mul1 as isize))
                                                                                                                .offset(LL as isize))
                                                                                                                .offset(i as isize);
                                                                                                            tmp10 = 0.50f64 * Dk * tmp0 * tmp1 * CGlobals::GL_Weight[i as usize]
                                                                                                                * Normk * Normk;
                                                                                                            sum += tmp10 * sj;
                                                                                                            sumr += tmp10 * sjp * Normk;
                                                                                                        }
                                                                                                        i += 1;
                                                                                                    }
                                                                                                }
                                                                                                'port_c_scope_21635: {
                                                                                                    M0 = -L0;
                                                                                                    while M0 <= L0 {
                                                                                                        'port_c_scope_21639: {
                                                                                                            'port_c_scope_21640: {
                                                                                                                M1 = -L1;
                                                                                                                while M1 <= L1 {
                                                                                                                    'port_c_scope_21644: {
                                                                                                                        Csum = Complex(0.0f64, 0.0f64);
                                                                                                                        Csumr = Complex(0.0f64, 0.0f64);
                                                                                                                        Csumt = Complex(0.0f64, 0.0f64);
                                                                                                                        Csump = Complex(0.0f64, 0.0f64);
                                                                                                                        'port_c_scope_21649: {
                                                                                                                            m = -LL;
                                                                                                                            while m <= LL {
                                                                                                                                'port_c_scope_21978: {
                                                                                                                                    if M1 - m == M0 {
                                                                                                                                        'port_c_scope_21981: {
                                                                                                                                            ComplexSH(
                                                                                                                                                LL,
                                                                                                                                                m,
                                                                                                                                                theta,
                                                                                                                                                phi,
                                                                                                                                                &raw mut SH as *mut ::core::ffi::c_double,
                                                                                                                                                &raw mut dSHt as *mut ::core::ffi::c_double,
                                                                                                                                                &raw mut dSHp as *mut ::core::ffi::c_double,
                                                                                                                                            );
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
                                                                                                                                            gant = pow(-1.0f64, abs(m) as ::core::ffi::c_double)
                                                                                                                                                * Gaunt(L0, M0, L1, M1, LL, -m);
                                                                                                                                            Ctmp2 = CRmul(CY, gant);
                                                                                                                                            Csum = Cadd(Csum, Ctmp2);
                                                                                                                                            Ctmp2 = CRmul(CYt, gant);
                                                                                                                                            Csumt = Cadd(Csumt, Ctmp2);
                                                                                                                                            Ctmp2 = CRmul(CYp, gant);
                                                                                                                                            Csump = Cadd(Csump, Ctmp2);
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                                m += 1;
                                                                                                                            }
                                                                                                                        }
                                                                                                                        Ctmp1 = CRmul(Csum, sum);
                                                                                                                        *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                        Ctmp1 = CRmul(Csum, sumr);
                                                                                                                        *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                        Ctmp1 = CRmul(Csumt, sum);
                                                                                                                        *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                        Ctmp1 = CRmul(Csump, sum);
                                                                                                                        *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                    }
                                                                                                                    M1 += 1;
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                        M0 += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    LL += 1;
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
                    'port_c_scope_19773: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_21578: {
                                free(*SphB.offset(LL as isize) as *mut ::core::ffi::c_void);
                            }
                            LL += 1;
                        }
                    }
                    free(SphB as *mut ::core::ffi::c_void);
                    'port_c_scope_19775: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_21543: {
                                free(*SphBp.offset(LL as isize) as *mut ::core::ffi::c_void);
                            }
                            LL += 1;
                        }
                    }
                    free(SphBp as *mut ::core::ffi::c_void);
                    'port_c_scope_19777: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_21152: {
                                'port_c_scope_21153: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_21157: {
                                            'port_c_scope_21158: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_21162: {
                                                        'port_c_scope_21163: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_21167: {
                                                                    if L0 <= L1 {
                                                                        'port_c_scope_21170: {
                                                                            'port_c_scope_21171: {
                                                                                M0 = -L0;
                                                                                while M0 <= L0 {
                                                                                    'port_c_scope_21175: {
                                                                                        'port_c_scope_21176: {
                                                                                            M1 =
                                                                                                -L1;
                                                                                            while M1 <= L1 {
                                                                                                'port_c_scope_21180: {
                                                                                                    *(*(*(*(*(*TmpHNA.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                    *(*(*(*(*(*TmpHNAr.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                    *(*(*(*(*(*TmpHNAt.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                    *(*(*(*(*(*TmpHNAp.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                }
                                                                                                M1 += 1;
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
                    num0 = 0 as ::core::ffi::c_int;
                    'port_c_scope_19779: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                            'port_c_scope_19804: {
                                'port_c_scope_19805: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Cwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_19809: {
                                            num1 = 0 as ::core::ffi::c_int;
                                            'port_c_scope_19811: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Cwan as isize)
                                                {
                                                    'port_c_scope_19829: {
                                                        'port_c_scope_19830: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Cwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_19834: {
                                                                    'port_c_scope_19835: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_20687: {
                                                                                'port_c_scope_20688: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_20692: {
                                                                                            CsumS0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumSr = Complex(0.0f64, 0.0f64);
                                                                                            CsumSt = Complex(0.0f64, 0.0f64);
                                                                                            CsumSp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_20697: {
                                                                                                k = -L0;
                                                                                                while k <= L0 {
                                                                                                    'port_c_scope_20777: {
                                                                                                        Ctmp1 = Conjg(
                                                                                                            CGlobals::Comp2Real[L0
                                                                                                                as usize][(L0 + M0) as usize][(L0 + k) as usize],
                                                                                                        );
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumS0 = Cadd(CsumS0, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSr = Cadd(CsumSr, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSt = Cadd(CsumSt, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSp = Cadd(CsumSp, Ctmp2);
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
                                                                                        }
                                                                                        M1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            M0 += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_19836: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_19854: {
                                                                                'port_c_scope_19855: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_19859: {
                                                                                            CsumS0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumSr = Complex(0.0f64, 0.0f64);
                                                                                            CsumSt = Complex(0.0f64, 0.0f64);
                                                                                            CsumSp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_19864: {
                                                                                                k = -L1;
                                                                                                while k <= L1 {
                                                                                                    'port_c_scope_20416: {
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
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            *(*(*(*(*HVNA2.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 8.0f64 * CsumS0.r;
                                                                                            if h_AN != 0 as ::core::ffi::c_int {
                                                                                                'port_c_scope_19868: {
                                                                                                    if fabs(siT) < 10e-14f64 {
                                                                                                        'port_c_scope_19981: {
                                                                                                            *(*(*(*(*HVNA2.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumSr.r + coT * coP / r * CsumSt.r);
                                                                                                            *(*(*(*(*HVNA2.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumSr.r + coT * siP / r * CsumSt.r);
                                                                                                            *(*(*(*(*HVNA2.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumSr.r - siT / r * CsumSt.r);
                                                                                                        }
                                                                                                    } else {
                                                                                                        'port_c_scope_19982: {
                                                                                                            *(*(*(*(*HVNA2.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumSr.r + coT * coP / r * CsumSt.r
                                                                                                                    - siP / siT / r * CsumSp.r);
                                                                                                            *(*(*(*(*HVNA2.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumSr.r + coT * siP / r * CsumSt.r
                                                                                                                    + coP / siT / r * CsumSp.r);
                                                                                                            *(*(*(*(*HVNA2.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumSr.r - siT / r * CsumSt.r);
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            } else {
                                                                                                'port_c_scope_19869: {
                                                                                                    *(*(*(*(*HVNA2.offset(1 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*HVNA2.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*HVNA2.offset(3 as ::core::ffi::c_int as isize))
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
        'port_c_scope_18768: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_19548: {
                    'port_c_scope_19549: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_19564: {
                                'port_c_scope_19565: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_19584: {
                                            'port_c_scope_19585: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19608: {
                                                        'port_c_scope_19609: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_19636: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNA.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNA.offset(i as isize))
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
                                                *(*(*TmpHNA.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNA.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNA.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNA as *mut ::core::ffi::c_void);
        'port_c_scope_18770: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_19353: {
                    'port_c_scope_19354: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_19369: {
                                'port_c_scope_19370: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_19389: {
                                            'port_c_scope_19390: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19413: {
                                                        'port_c_scope_19414: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_19441: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNAr.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNAr.offset(i as isize))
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
                                                *(*(*TmpHNAr.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNAr.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNAr.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNAr as *mut ::core::ffi::c_void);
        'port_c_scope_18772: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_19158: {
                    'port_c_scope_19159: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_19174: {
                                'port_c_scope_19175: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_19194: {
                                            'port_c_scope_19195: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19218: {
                                                        'port_c_scope_19219: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_19246: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNAt.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNAt.offset(i as isize))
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
                                                *(*(*TmpHNAt.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNAt.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNAt.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNAt as *mut ::core::ffi::c_void);
        'port_c_scope_18774: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_18959: {
                    'port_c_scope_18960: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_18975: {
                                'port_c_scope_18976: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_18996: {
                                            'port_c_scope_18997: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19021: {
                                                        'port_c_scope_19022: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_19050: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNAp.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNAp.offset(i as isize))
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
                                                *(*(*TmpHNAp.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNAp.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNAp.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNAp as *mut ::core::ffi::c_void);
        'port_c_scope_18776: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_18918: {
                    free(*CmatS0.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatS0 as *mut ::core::ffi::c_void);
        'port_c_scope_18778: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_18877: {
                    free(*CmatSr.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatSr as *mut ::core::ffi::c_void);
        'port_c_scope_18780: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_18836: {
                    free(*CmatSt.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatSt as *mut ::core::ffi::c_void);
        'port_c_scope_18782: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_18794: {
                    free(*CmatSp.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatSp as *mut ::core::ffi::c_void);

        crate::port_openmp_next::flush();
    });
    'port_c_scope_18506: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_18546: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_18549: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                        'port_c_scope_18649: {
                            'port_c_scope_18650: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                    'port_c_scope_18654: {
                                        *(*(*(*HVNA.offset(Mc_AN as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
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
                'port_c_scope_18550: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_18554: {
                            'port_c_scope_18555: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                    'port_c_scope_18559: {
                                        'port_c_scope_18560: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *CGlobals::Spe_Total_NO.offset(Cwan as isize)
                                            {
                                                'port_c_scope_18564: {
                                                    *(*(*(*HVNA.offset(Mc_AN as isize))
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                    .offset(i as isize))
                                                    .offset(j as isize) += *(*(*(*(*HVNA2
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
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
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    free(OneD2Mc_AN as *mut ::core::ffi::c_void);
    free(OneD2h_AN as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Set_VNA3(
    mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut L2: ::core::ffi::c_int = 0;
    let mut L3: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut GL: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Ls: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut Lmax: ::core::ffi::c_int = 0;
    let mut size_TmpHNA: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut tmp5: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Num_RVNA: ::core::ffi::c_int = 0;
    let mut OneD_Nloop: ::core::ffi::c_int = 0;
    let mut OneD2Mc_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut OneD2h_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    dtime(&raw mut TStime);
    size_TmpHNA = (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
        + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (2 as ::core::ffi::c_int
            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int)
        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
        * CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        * (2 as ::core::ffi::c_int
            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
            + 1 as ::core::ffi::c_int);
    if firsttime != 0 {
        'port_c_scope_18283: {
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNA\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNAr\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNAt\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            PrintMemory(
                b"Set_ProExpn_VNA: TmpHNAp\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_TmpHNA as usize) as ::core::ffi::c_long,
                NULL.cast(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_11490: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_18241: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_18243: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_18247: {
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
    'port_c_scope_11494: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_18147: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_18149: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_18153: {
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
    crate::port_openmp::parallel(&|| 'port_c_scope_11495: {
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
        let mut L0: ::core::ffi::c_int = 0;
        let mut Mul0: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut Mul1: ::core::ffi::c_int = 0;
        let mut M0: ::core::ffi::c_int = 0;
        let mut M1: ::core::ffi::c_int = 0;
        let mut LL: ::core::ffi::c_int = 0;
        let mut Lmax_Four_Int: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut l: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut num0: ::core::ffi::c_int = 0;
        let mut num1: ::core::ffi::c_int = 0;
        let mut dx: ::core::ffi::c_double = 0.;
        let mut dy: ::core::ffi::c_double = 0.;
        let mut dz: ::core::ffi::c_double = 0.;
        let mut siT: ::core::ffi::c_double = 0.;
        let mut coT: ::core::ffi::c_double = 0.;
        let mut siP: ::core::ffi::c_double = 0.;
        let mut coP: ::core::ffi::c_double = 0.;
        let mut Normk: ::core::ffi::c_double = 0.;
        let mut kmin: ::core::ffi::c_double = 0.;
        let mut kmax: ::core::ffi::c_double = 0.;
        let mut Sk: ::core::ffi::c_double = 0.;
        let mut Dk: ::core::ffi::c_double = 0.;
        let mut gant: ::core::ffi::c_double = 0.;
        let mut r: ::core::ffi::c_double = 0.;
        let mut theta: ::core::ffi::c_double = 0.;
        let mut phi: ::core::ffi::c_double = 0.;
        let mut SH: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHt: [::core::ffi::c_double; 2] = [0.; 2];
        let mut dSHp: [::core::ffi::c_double; 2] = [0.; 2];
        let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut sum: ::core::ffi::c_double = 0.;
        let mut sumr: ::core::ffi::c_double = 0.;
        let mut sj: ::core::ffi::c_double = 0.;
        let mut sjp: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp10: ::core::ffi::c_double = 0.;
        let mut SphB: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut SphBp: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut tmp_SphB: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut tmp_SphBp: *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut Ctmp0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Cpow: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csum: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csumr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csumt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut Csump: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumS0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSr: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CsumSp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CY1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYt1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CYp1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut CmatS0: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSr: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSt: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut CmatSp: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut TmpHNA: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpHNAr: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpHNAt: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        let mut TmpHNAp: *mut *mut *mut *mut *mut *mut dcomplex =
            ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
        TmpHNA = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_11565: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_17879: {
                    let fresh0 = &raw mut *TmpHNA.offset(i as isize);
                    *fresh0 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_17881: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_17885: {
                                let fresh1 =
                                    &raw mut *(*TmpHNA.offset(i as isize)).offset(j as isize);
                                *fresh1 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_17887: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17891: {
                                            let fresh2 = &raw mut *(*(*TmpHNA.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh2 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_17893: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17897: {
                                                        let fresh3 = &raw mut *(*(*(*TmpHNA
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh3 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_17899: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_17903: {
                                                                    let fresh4 =
                                                                        &raw mut *(*(*(*(*TmpHNA.offset(
                                                                            i as isize,
                                                                        ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh4 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        TmpHNAr = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_11567: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_17615: {
                    let fresh5 = &raw mut *TmpHNAr.offset(i as isize);
                    *fresh5 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_17617: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_17621: {
                                let fresh6 =
                                    &raw mut *(*TmpHNAr.offset(i as isize)).offset(j as isize);
                                *fresh6 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_17623: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17627: {
                                            let fresh7 = &raw mut *(*(*TmpHNAr.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh7 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_17629: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17633: {
                                                        let fresh8 = &raw mut *(*(*(*TmpHNAr
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh8 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_17635: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_17639: {
                                                                    let fresh9 =
                                                                        &raw mut *(*(*(*(*TmpHNAr
                                                                            .offset(
                                                                                i as isize,
                                                                            ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh9 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        TmpHNAt = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_11569: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_17351: {
                    let fresh10 = &raw mut *TmpHNAt.offset(i as isize);
                    *fresh10 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_17353: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_17357: {
                                let fresh11 =
                                    &raw mut *(*TmpHNAt.offset(i as isize)).offset(j as isize);
                                *fresh11 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_17359: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17363: {
                                            let fresh12 = &raw mut *(*(*TmpHNAt
                                                .offset(i as isize))
                                            .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh12 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_17365: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17369: {
                                                        let fresh13 = &raw mut *(*(*(*TmpHNAt
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh13 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_17371: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_17375: {
                                                                    let fresh14 =
                                                                        &raw mut *(*(*(*(*TmpHNAt
                                                                            .offset(
                                                                                i as isize,
                                                                            ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh14 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        TmpHNAp = malloc(
            (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                    as size_t,
            ),
        ) as *mut *mut *mut *mut *mut *mut dcomplex;
        'port_c_scope_11571: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_17087: {
                    let fresh15 = &raw mut *TmpHNAp.offset(i as isize);
                    *fresh15 = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    ) as *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_17089: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_17093: {
                                let fresh16 =
                                    &raw mut *(*TmpHNAp.offset(i as isize)).offset(j as isize);
                                *fresh16 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                        .wrapping_mul(
                                            (2 as ::core::ffi::c_int
                                                * (CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut dcomplex;
                                'port_c_scope_17095: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17099: {
                                            let fresh17 = &raw mut *(*(*TmpHNAp
                                                .offset(i as isize))
                                            .offset(j as isize))
                                            .offset(k as isize);
                                            *fresh17 = malloc(
                                                (::core::mem::size_of::<*mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::List_YOUSO
                                                            [25 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut dcomplex;
                                            'port_c_scope_17101: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17105: {
                                                        let fresh18 = &raw mut *(*(*(*TmpHNAp
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                        *fresh18 = malloc(
                                                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                                ),
                                                        ) as *mut *mut dcomplex;
                                                        'port_c_scope_17107: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_17111: {
                                                                    let fresh19 =
                                                                        &raw mut *(*(*(*(*TmpHNAp
                                                                            .offset(
                                                                                i as isize,
                                                                            ))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize))
                                                                        .offset(m as isize);
                                                                    *fresh19 = malloc(
                                                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                                                                        + 1 as ::core::ffi::c_int) + 1 as ::core::ffi::c_int)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut dcomplex;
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
        CmatS0 = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_11573: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_17015: {
                    let fresh20 = &raw mut *CmatS0.offset(i as isize);
                    *fresh20 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatSr = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_11575: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_16943: {
                    let fresh21 = &raw mut *CmatSr.offset(i as isize);
                    *fresh21 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatSt = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_11577: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_16871: {
                    let fresh22 = &raw mut *CmatSt.offset(i as isize);
                    *fresh22 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        CmatSp = malloc(
            (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                (2 as ::core::ffi::c_int
                    * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int)
                    + 1 as ::core::ffi::c_int) as size_t,
            ),
        ) as *mut *mut dcomplex;
        'port_c_scope_11579: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_16799: {
                    let fresh23 = &raw mut *CmatSp.offset(i as isize);
                    *fresh23 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    )) as *mut dcomplex;
                }
                i += 1;
            }
        }
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_11583: {
            Nloop = OMPID * OneD_Nloop / Nthrds;
            while Nloop < (OMPID + 1 as ::core::ffi::c_int) * OneD_Nloop / Nthrds {
                'port_c_scope_12552: {
                    dtime(&raw mut Stime_atom);
                    Mc_AN = *OneD2Mc_AN.offset(Nloop as isize);
                    h_AN = *OneD2h_AN.offset(Nloop as isize);
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                    Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                    dx = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::atv.offset(Rnh as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                    dy = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::atv.offset(Rnh as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                    dz = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::atv.offset(Rnh as isize))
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
                    kmin = Radial_kmin;
                    kmax = CGlobals::PAO_Nkmax;
                    Sk = kmax + kmin;
                    Dk = kmax - kmin;
                    'port_c_scope_12577: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Hwan as isize) {
                            'port_c_scope_16229: {
                                'port_c_scope_16230: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Hwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_16234: {
                                            'port_c_scope_16235: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_16239: {
                                                        'port_c_scope_16240: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Hwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_16244: {
                                                                    'port_c_scope_16245: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_16249: {
                                                                                'port_c_scope_16250: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_16254: {
                                                                                            *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                .offset(Mul0 as isize))
                                                                                                .offset((L0 + M0) as isize))
                                                                                                .offset(L1 as isize))
                                                                                                .offset(Mul1 as isize))
                                                                                                .offset((L1 + M1) as isize) = Complex(0.0f64, 0.0f64);
                                                                                            *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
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
                    Lmax_Four_Int =
                        2 as ::core::ffi::c_int * *CGlobals::Spe_MaxL_Basis.offset(Hwan as isize);
                    SphB = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12580: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_16175: {
                                let fresh24 = &raw mut *SphB.offset(LL as isize);
                                *fresh24 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(GL_Mesh as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            LL += 1;
                        }
                    }
                    SphBp = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul((Lmax_Four_Int + 3 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12582: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_16131: {
                                let fresh25 = &raw mut *SphBp.offset(LL as isize);
                                *fresh25 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(GL_Mesh as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            LL += 1;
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
                    'port_c_scope_12585: {
                        i = 0 as ::core::ffi::c_int;
                        while i < GL_Mesh {
                            'port_c_scope_15347: {
                                Normk = CGlobals::GL_NormK[i as usize];
                                Spherical_Bessel2(Normk * r, Lmax_Four_Int, tmp_SphB, tmp_SphBp);
                                'port_c_scope_15350: {
                                    LL = 0 as ::core::ffi::c_int;
                                    while LL <= Lmax_Four_Int {
                                        'port_c_scope_15354: {
                                            *(*SphB.offset(LL as isize)).offset(i as isize) =
                                                *tmp_SphB.offset(LL as isize);
                                            *(*SphBp.offset(LL as isize)).offset(i as isize) =
                                                *tmp_SphBp.offset(LL as isize);
                                        }
                                        LL += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    free(tmp_SphB as *mut ::core::ffi::c_void);
                    free(tmp_SphBp as *mut ::core::ffi::c_void);
                    'port_c_scope_12588: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Hwan as isize) {
                            'port_c_scope_14444: {
                                'port_c_scope_14445: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Hwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_14449: {
                                            'port_c_scope_14450: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_14454: {
                                                        'port_c_scope_14455: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Hwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_14459: {
                                                                    if L0 <= L1 {
                                                                        'port_c_scope_14462: {
                                                                            Lmax_Four_Int = 2 as ::core::ffi::c_int * L1;
                                                                            'port_c_scope_14464: {
                                                                                LL = 0 as ::core::ffi::c_int;
                                                                                while LL
                                                                                    <= Lmax_Four_Int
                                                                                {
                                                                                    'port_c_scope_14468: {
                                                                                        if abs(L1 - LL) <= L0 && L0 <= L1 + LL {
                                                                                            'port_c_scope_14471: {
                                                                                                sum = 0.0f64;
                                                                                                sumr = 0.0f64;
                                                                                                'port_c_scope_14474: {
                                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                                    while i < GL_Mesh {
                                                                                                        'port_c_scope_15087: {
                                                                                                            Normk = CGlobals::GL_NormK[i as usize];
                                                                                                            sj = *(*SphB.offset(LL as isize)).offset(i as isize);
                                                                                                            sjp = *(*SphBp.offset(LL as isize)).offset(i as isize);
                                                                                                            tmp0 = *(*CGlobals::Spe_CrudeVNA_Bessel.offset(Cwan as isize))
                                                                                                                .offset(i as isize);
                                                                                                            tmp1 = *(*(*(*(*(*(*CGlobals::Spe_ProductRF_Bessel
                                                                                                                .offset(Hwan as isize))
                                                                                                                .offset(L0 as isize))
                                                                                                                .offset(Mul0 as isize))
                                                                                                                .offset(L1 as isize))
                                                                                                                .offset(Mul1 as isize))
                                                                                                                .offset(LL as isize))
                                                                                                                .offset(i as isize);
                                                                                                            tmp10 = 0.50f64 * Dk * tmp0 * tmp1 * CGlobals::GL_Weight[i as usize]
                                                                                                                * Normk * Normk;
                                                                                                            sum += tmp10 * sj;
                                                                                                            sumr += tmp10 * sjp * Normk;
                                                                                                        }
                                                                                                        i += 1;
                                                                                                    }
                                                                                                }
                                                                                                'port_c_scope_14475: {
                                                                                                    M0 = -L0;
                                                                                                    while M0 <= L0 {
                                                                                                        'port_c_scope_14479: {
                                                                                                            'port_c_scope_14480: {
                                                                                                                M1 = -L1;
                                                                                                                while M1 <= L1 {
                                                                                                                    'port_c_scope_14484: {
                                                                                                                        Csum = Complex(0.0f64, 0.0f64);
                                                                                                                        Csumr = Complex(0.0f64, 0.0f64);
                                                                                                                        Csumt = Complex(0.0f64, 0.0f64);
                                                                                                                        Csump = Complex(0.0f64, 0.0f64);
                                                                                                                        'port_c_scope_14489: {
                                                                                                                            m = -LL;
                                                                                                                            while m <= LL {
                                                                                                                                'port_c_scope_14824: {
                                                                                                                                    if M1 - m == M0 {
                                                                                                                                        'port_c_scope_14827: {
                                                                                                                                            ComplexSH(
                                                                                                                                                LL,
                                                                                                                                                m,
                                                                                                                                                theta,
                                                                                                                                                phi,
                                                                                                                                                &raw mut SH as *mut ::core::ffi::c_double,
                                                                                                                                                &raw mut dSHt as *mut ::core::ffi::c_double,
                                                                                                                                                &raw mut dSHp as *mut ::core::ffi::c_double,
                                                                                                                                            );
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
                                                                                                                                            gant = pow(-1.0f64, abs(m) as ::core::ffi::c_double)
                                                                                                                                                * Gaunt(L0, M0, L1, M1, LL, -m);
                                                                                                                                            Ctmp2 = CRmul(CY, gant);
                                                                                                                                            Csum = Cadd(Csum, Ctmp2);
                                                                                                                                            Ctmp2 = CRmul(CYt, gant);
                                                                                                                                            Csumt = Cadd(Csumt, Ctmp2);
                                                                                                                                            Ctmp2 = CRmul(CYp, gant);
                                                                                                                                            Csump = Cadd(Csump, Ctmp2);
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                                m += 1;
                                                                                                                            }
                                                                                                                        }
                                                                                                                        Ctmp1 = CRmul(Csum, sum);
                                                                                                                        *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                        Ctmp1 = CRmul(Csum, sumr);
                                                                                                                        *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                        Ctmp1 = CRmul(Csumt, sum);
                                                                                                                        *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                        Ctmp1 = CRmul(Csump, sum);
                                                                                                                        *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                                            .offset(Mul0 as isize))
                                                                                                                            .offset((L0 + M0) as isize))
                                                                                                                            .offset(L1 as isize))
                                                                                                                            .offset(Mul1 as isize))
                                                                                                                            .offset((L1 + M1) as isize) = Cadd(
                                                                                                                            *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                                                .offset(Mul0 as isize))
                                                                                                                                .offset((L0 + M0) as isize))
                                                                                                                                .offset(L1 as isize))
                                                                                                                                .offset(Mul1 as isize))
                                                                                                                                .offset((L1 + M1) as isize),
                                                                                                                            Ctmp1,
                                                                                                                        );
                                                                                                                    }
                                                                                                                    M1 += 1;
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                        M0 += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    LL += 1;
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
                    'port_c_scope_12589: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_14418: {
                                free(*SphB.offset(LL as isize) as *mut ::core::ffi::c_void);
                            }
                            LL += 1;
                        }
                    }
                    free(SphB as *mut ::core::ffi::c_void);
                    'port_c_scope_12591: {
                        LL = 0 as ::core::ffi::c_int;
                        while LL < Lmax_Four_Int + 3 as ::core::ffi::c_int {
                            'port_c_scope_14383: {
                                free(*SphBp.offset(LL as isize) as *mut ::core::ffi::c_void);
                            }
                            LL += 1;
                        }
                    }
                    free(SphBp as *mut ::core::ffi::c_void);
                    'port_c_scope_12593: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Hwan as isize) {
                            'port_c_scope_13992: {
                                'port_c_scope_13993: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Hwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_13997: {
                                            'port_c_scope_13998: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_14002: {
                                                        'port_c_scope_14003: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Hwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_14007: {
                                                                    if L0 <= L1 {
                                                                        'port_c_scope_14010: {
                                                                            'port_c_scope_14011: {
                                                                                M0 = -L0;
                                                                                while M0 <= L0 {
                                                                                    'port_c_scope_14015: {
                                                                                        'port_c_scope_14016: {
                                                                                            M1 =
                                                                                                -L1;
                                                                                            while M1 <= L1 {
                                                                                                'port_c_scope_14020: {
                                                                                                    *(*(*(*(*(*TmpHNA.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                    *(*(*(*(*(*TmpHNAr.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                    *(*(*(*(*(*TmpHNAt.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                    *(*(*(*(*(*TmpHNAp.offset(L1 as isize))
                                                                                                        .offset(Mul1 as isize))
                                                                                                        .offset((L1 + M1) as isize))
                                                                                                        .offset(L0 as isize))
                                                                                                        .offset(Mul0 as isize))
                                                                                                        .offset((L0 + M0) as isize) = Conjg(
                                                                                                        *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + M0) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize),
                                                                                                    );
                                                                                                }
                                                                                                M1 += 1;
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
                    num0 = 0 as ::core::ffi::c_int;
                    'port_c_scope_12595: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Hwan as isize) {
                            'port_c_scope_12621: {
                                'port_c_scope_12622: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(Hwan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_12626: {
                                            num1 = 0 as ::core::ffi::c_int;
                                            'port_c_scope_12628: {
                                                L1 = 0 as ::core::ffi::c_int;
                                                while L1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(Hwan as isize)
                                                {
                                                    'port_c_scope_12646: {
                                                        'port_c_scope_12647: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(Hwan as isize))
                                                                .offset(L1 as isize)
                                                            {
                                                                'port_c_scope_12651: {
                                                                    'port_c_scope_12652: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_13522: {
                                                                                'port_c_scope_13523: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_13527: {
                                                                                            CsumS0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumSr = Complex(0.0f64, 0.0f64);
                                                                                            CsumSt = Complex(0.0f64, 0.0f64);
                                                                                            CsumSp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_13532: {
                                                                                                k = -L0;
                                                                                                while k <= L0 {
                                                                                                    'port_c_scope_13612: {
                                                                                                        Ctmp1 = Conjg(
                                                                                                            CGlobals::Comp2Real[L0
                                                                                                                as usize][(L0 + M0) as usize][(L0 + k) as usize],
                                                                                                        );
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNA.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumS0 = Cadd(CsumS0, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNAr.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSr = Cadd(CsumSr, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNAt.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSt = Cadd(CsumSt, Ctmp2);
                                                                                                        Ctmp0 = *(*(*(*(*(*TmpHNAp.offset(L0 as isize))
                                                                                                            .offset(Mul0 as isize))
                                                                                                            .offset((L0 + k) as isize))
                                                                                                            .offset(L1 as isize))
                                                                                                            .offset(Mul1 as isize))
                                                                                                            .offset((L1 + M1) as isize);
                                                                                                        Ctmp2 = Cmul(Ctmp1, Ctmp0);
                                                                                                        CsumSp = Cadd(CsumSp, Ctmp2);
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
                                                                                        }
                                                                                        M1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            M0 += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_12653: {
                                                                        M0 = -L0;
                                                                        while M0 <= L0 {
                                                                            'port_c_scope_12671: {
                                                                                'port_c_scope_12672: {
                                                                                    M1 = -L1;
                                                                                    while M1 <= L1 {
                                                                                        'port_c_scope_12676: {
                                                                                            CsumS0 = Complex(0.0f64, 0.0f64);
                                                                                            CsumSr = Complex(0.0f64, 0.0f64);
                                                                                            CsumSt = Complex(0.0f64, 0.0f64);
                                                                                            CsumSp = Complex(0.0f64, 0.0f64);
                                                                                            'port_c_scope_12681: {
                                                                                                k = -L1;
                                                                                                while k <= L1 {
                                                                                                    'port_c_scope_13234: {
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
                                                                                                    }
                                                                                                    k += 1;
                                                                                                }
                                                                                            }
                                                                                            *(*(*(*(*HVNA3.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                .offset((num1 + L1 + M1) as isize) = 8.0f64 * CsumS0.r;
                                                                                            if h_AN != 0 as ::core::ffi::c_int {
                                                                                                'port_c_scope_12685: {
                                                                                                    if fabs(siT) < 10e-14f64 {
                                                                                                        'port_c_scope_12798: {
                                                                                                            *(*(*(*(*HVNA3.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumSr.r + coT * coP / r * CsumSt.r);
                                                                                                            *(*(*(*(*HVNA3.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumSr.r + coT * siP / r * CsumSt.r);
                                                                                                            *(*(*(*(*HVNA3.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumSr.r - siT / r * CsumSt.r);
                                                                                                        }
                                                                                                    } else {
                                                                                                        'port_c_scope_12799: {
                                                                                                            *(*(*(*(*HVNA3.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * coP * CsumSr.r + coT * coP / r * CsumSt.r
                                                                                                                    - siP / siT / r * CsumSp.r);
                                                                                                            *(*(*(*(*HVNA3.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (siT * siP * CsumSr.r + coT * siP / r * CsumSt.r
                                                                                                                    + coP / siT / r * CsumSp.r);
                                                                                                            *(*(*(*(*HVNA3.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset((num0 + L0 + M0) as isize))
                                                                                                                .offset((num1 + L1 + M1) as isize) = -8.0f64
                                                                                                                * (coT * CsumSr.r - siT / r * CsumSt.r);
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            } else {
                                                                                                'port_c_scope_12686: {
                                                                                                    *(*(*(*(*HVNA3.offset(1 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*HVNA3.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset((num0 + L0 + M0) as isize))
                                                                                                        .offset((num1 + L1 + M1) as isize) = 0.0f64;
                                                                                                    *(*(*(*(*HVNA3.offset(3 as ::core::ffi::c_int as isize))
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
        'port_c_scope_11584: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_12364: {
                    'port_c_scope_12365: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_12380: {
                                'port_c_scope_12381: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_12400: {
                                            'port_c_scope_12401: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_12424: {
                                                        'port_c_scope_12425: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_12452: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNA.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNA.offset(i as isize))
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
                                                *(*(*TmpHNA.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNA.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNA.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNA as *mut ::core::ffi::c_void);
        'port_c_scope_11586: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_12169: {
                    'port_c_scope_12170: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_12185: {
                                'port_c_scope_12186: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_12205: {
                                            'port_c_scope_12206: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_12229: {
                                                        'port_c_scope_12230: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_12257: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNAr.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNAr.offset(i as isize))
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
                                                *(*(*TmpHNAr.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNAr.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNAr.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNAr as *mut ::core::ffi::c_void);
        'port_c_scope_11588: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_11974: {
                    'port_c_scope_11975: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_11990: {
                                'port_c_scope_11991: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_12010: {
                                            'port_c_scope_12011: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_12034: {
                                                        'port_c_scope_12035: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_12062: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNAt.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNAt.offset(i as isize))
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
                                                *(*(*TmpHNAt.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNAt.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNAt.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNAt as *mut ::core::ffi::c_void);
        'port_c_scope_11590: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_11775: {
                    'port_c_scope_11776: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                            'port_c_scope_11791: {
                                'port_c_scope_11792: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int
                                        * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                            + 1 as ::core::ffi::c_int)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_11812: {
                                            'port_c_scope_11813: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::List_YOUSO
                                                    [25 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_11837: {
                                                        'port_c_scope_11838: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < CGlobals::List_YOUSO
                                                                [24 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_11866: {
                                                                    free(
                                                                        *(*(*(*(*TmpHNAp.offset(i as isize)).offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize))
                                                                            .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*(*TmpHNAp.offset(i as isize))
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
                                                *(*(*TmpHNAp.offset(i as isize)).offset(j as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*(*TmpHNAp.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(*TmpHNAp.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(TmpHNAp as *mut ::core::ffi::c_void);
        'port_c_scope_11592: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_11734: {
                    free(*CmatS0.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatS0 as *mut ::core::ffi::c_void);
        'port_c_scope_11594: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_11693: {
                    free(*CmatSr.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatSr as *mut ::core::ffi::c_void);
        'port_c_scope_11596: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_11652: {
                    free(*CmatSt.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatSt as *mut ::core::ffi::c_void);
        'port_c_scope_11598: {
            i = 0 as ::core::ffi::c_int;
            while i < 2 as ::core::ffi::c_int
                * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int)
                + 1 as ::core::ffi::c_int
            {
                'port_c_scope_11610: {
                    free(*CmatSp.offset(i as isize) as *mut ::core::ffi::c_void);
                }
                i += 1;
            }
        }
        free(CmatSp as *mut ::core::ffi::c_void);

        crate::port_openmp_next::flush();
    });
    free(OneD2Mc_AN as *mut ::core::ffi::c_void);
    free(OneD2h_AN as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
pub const xmin: ::core::ffi::c_double = 0.0f64;
pub const asize_lmax: ::core::ffi::c_int = 30 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn Spherical_Bessel2(
    mut x: ::core::ffi::c_double,
    mut lmax: ::core::ffi::c_int,
    mut sb: *mut ::core::ffi::c_double,
    mut dsb: *mut ::core::ffi::c_double,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut nmax: ::core::ffi::c_int = 0;
    let mut tsb: [::core::ffi::c_double; (asize_lmax + 10) as usize] =
        [0.; (asize_lmax + 10) as usize];
    let mut invx: ::core::ffi::c_double = 0.;
    let mut vsb0: ::core::ffi::c_double = 0.;
    let mut vsb1: ::core::ffi::c_double = 0.;
    let mut vsb2: ::core::ffi::c_double = 0.;
    let mut vsbi: ::core::ffi::c_double = 0.;
    let mut j0: ::core::ffi::c_double = 0.;
    let mut j1: ::core::ffi::c_double = 0.;
    let mut j0p: ::core::ffi::c_double = 0.;
    let mut j1p: ::core::ffi::c_double = 0.;
    let mut sf: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut ix: ::core::ffi::c_double = 0.;
    let mut ix2: ::core::ffi::c_double = 0.;
    if x < 0.0f64 {
        'port_c_scope_16066: {
            printf(
                b"minus x is invalid for Spherical_Bessel\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    nmax = (lmax as ::core::ffi::c_double
        + 3 as ::core::ffi::c_int as ::core::ffi::c_double * x
        + 20 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    if nmax < 100 as ::core::ffi::c_int {
        nmax = 100 as ::core::ffi::c_int;
    }
    if asize_lmax < lmax + 1 as ::core::ffi::c_int {
        'port_c_scope_16017: {
            printf(
                b"asize_lmax should be larger than %d in Spherical_Bessel.c\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                lmax + 1 as ::core::ffi::c_int,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    if xmin < x {
        'port_c_scope_15430: {
            invx = 1.0f64 / x;
            vsb0 = 0.0f64;
            vsb1 = 1.0e-14f64;
            'port_c_scope_15530: {
                n = nmax - 1 as ::core::ffi::c_int;
                while (lmax + 2 as ::core::ffi::c_int) < n {
                    'port_c_scope_15925: {
                        vsb2 = (2.0f64 * n as ::core::ffi::c_double + 1.0f64) * invx * vsb1 - vsb0;
                        if 1.0e+250f64 < vsb2 {
                            'port_c_scope_15945: {
                                tmp = 1.0f64 / vsb2;
                                vsb2 *= tmp;
                                vsb1 *= tmp;
                            }
                        }
                        vsbi = vsb0;
                        vsb0 = vsb1;
                        vsb1 = vsb2;
                    }
                    n -= 1;
                }
            }
            n = lmax + 3 as ::core::ffi::c_int;
            tsb[(n - 1 as ::core::ffi::c_int) as usize] = vsb1;
            tsb[n as usize] = vsb0;
            tsb[(n + 1 as ::core::ffi::c_int) as usize] = vsbi;
            tmp = tsb[(n - 1 as ::core::ffi::c_int) as usize];
            tsb[(n - 1 as ::core::ffi::c_int) as usize] /= tmp;
            tsb[n as usize] /= tmp;
            'port_c_scope_15538: {
                n = lmax + 2 as ::core::ffi::c_int;
                while (0 as ::core::ffi::c_int) < n {
                    'port_c_scope_15757: {
                        tsb[(n - 1 as ::core::ffi::c_int) as usize] =
                            (2.0f64 * n as ::core::ffi::c_double + 1.0f64) * invx * tsb[n as usize]
                                - tsb[(n + 1 as ::core::ffi::c_int) as usize];
                        if 1.0e+250f64 < tsb[(n - 1 as ::core::ffi::c_int) as usize] {
                            'port_c_scope_15761: {
                                tmp = tsb[(n - 1 as ::core::ffi::c_int) as usize];
                                'port_c_scope_15763: {
                                    m = n - 1 as ::core::ffi::c_int;
                                    while m <= lmax + 1 as ::core::ffi::c_int {
                                        'port_c_scope_15767: {
                                            tsb[m as usize] /= tmp;
                                        }
                                        m += 1;
                                    }
                                }
                            }
                        }
                    }
                    n -= 1;
                }
            }
            si = sin(x);
            co = cos(x);
            ix = 1.0f64 / x;
            ix2 = ix * ix;
            j0 = si * ix;
            j1 = si * ix * ix - co * ix;
            if fabs(tsb[1 as ::core::ffi::c_int as usize])
                < fabs(tsb[0 as ::core::ffi::c_int as usize])
            {
                sf = j0 / tsb[0 as ::core::ffi::c_int as usize];
            } else {
                sf = j1 / tsb[1 as ::core::ffi::c_int as usize];
            }
            'port_c_scope_15546: {
                n = 0 as ::core::ffi::c_int;
                while n <= lmax + 1 as ::core::ffi::c_int {
                    'port_c_scope_15632: {
                        *sb.offset(n as isize) = tsb[n as usize] * sf;
                    }
                    n += 1;
                }
            }
            *dsb.offset(0 as ::core::ffi::c_int as isize) = co * ix - si * ix * ix;
            'port_c_scope_15548: {
                n = 1 as ::core::ffi::c_int;
                while n <= lmax {
                    'port_c_scope_15552: {
                        *dsb.offset(n as isize) = (n as ::core::ffi::c_double
                            * *sb.offset((n - 1 as ::core::ffi::c_int) as isize)
                            - (n as ::core::ffi::c_double + 1.0f64)
                                * *sb.offset((n + 1 as ::core::ffi::c_int) as isize))
                            / (2.0f64 * n as ::core::ffi::c_double + 1.0f64);
                    }
                    n += 1;
                }
            }
        }
    } else {
        'port_c_scope_15431: {
            'port_c_scope_15432: {
                n = 0 as ::core::ffi::c_int;
                while n <= lmax {
                    'port_c_scope_15510: {
                        *sb.offset(n as isize) = 0.0f64;
                    }
                    n += 1;
                }
            }
            *sb.offset(0 as ::core::ffi::c_int as isize) = 1.0f64;
            *dsb.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            'port_c_scope_15435: {
                n = 1 as ::core::ffi::c_int;
                while n <= lmax {
                    'port_c_scope_15439: {
                        *dsb.offset(n as isize) = (n as ::core::ffi::c_double
                            * *sb.offset((n - 1 as ::core::ffi::c_int) as isize)
                            - (n as ::core::ffi::c_double + 1.0f64)
                                * *sb.offset((n + 1 as ::core::ffi::c_int) as isize))
                            / (2.0f64 * n as ::core::ffi::c_double + 1.0f64);
                    }
                    n += 1;
                }
            }
        }
    };
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_float: ompi_predefined_datatype_t;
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
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; (super::GL_Mesh + 2) as usize];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; (super::GL_Mesh + 2) as usize];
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
        pub(super) static mut GL_NormK: [::core::ffi::c_double; (super::GL_Mesh + 2) as usize];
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
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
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
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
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
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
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
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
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
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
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
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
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
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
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
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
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
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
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
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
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
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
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
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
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
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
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
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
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
