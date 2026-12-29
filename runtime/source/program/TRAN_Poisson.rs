// Original source: source/TRAN_Poisson.c.
// /**********************************************************************
//   TRAN_Poisson.c:
//
//      TRAN_Poisson.c is a subroutine to solve Poisson's equation with
//      the boundary conditions using FFT and a finite difference method.
//
//   Log of TRAN_Poisson.c:
//
//      09/July/2008  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn FFT_Density(
        den_flag: ::core::ffi::c_int,
        ReDenk: *mut ::core::ffi::c_double,
        ImDenk: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Get_Value_inReal(
        complex_flag: ::core::ffi::c_int,
        ReVr: *mut ::core::ffi::c_double,
        ImVr: *mut ::core::ffi::c_double,
        ReVk: *mut ::core::ffi::c_double,
        ImVk: *mut ::core::ffi::c_double,
    );
    fn Dot_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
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
    fn zgtsv_(
        n: *mut INTEGER,
        nrhs: *mut INTEGER,
        dl: *mut dcomplex,
        d__: *mut dcomplex,
        du: *mut dcomplex,
        b: *mut dcomplex,
        ldb: *mut INTEGER,
        info: *mut INTEGER,
    );
    fn zgesv_(
        n: *mut INTEGER,
        nrhs: *mut INTEGER,
        a: *mut dcomplex,
        lda: *mut INTEGER,
        ipiv: *mut INTEGER,
        b: *mut dcomplex,
        ldb: *mut INTEGER,
        info: *mut INTEGER,
    );
    fn fftw_destroy_plan(p: fftw_plan);
    fn fftw_execute(p: fftw_plan);
    fn fftw_plan_dft_1d(
        n: ::core::ffi::c_int,
        r#in: *mut fftw_complex,
        out: *mut fftw_complex,
        sign: ::core::ffi::c_int,
        flags: ::core::ffi::c_uint,
    ) -> fftw_plan;
    fn fftw_free(p: *mut ::core::ffi::c_void);
    fn fftw_cleanup();
    fn fftw_malloc(n: size_t) -> *mut ::core::ffi::c_void;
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
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
pub type EXX_t = EXX_Struct;
pub type fftw_complex = [::core::ffi::c_double; 2];
pub type fftw_plan = *mut fftw_plan_s;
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Poisson(
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
    mut SCF_iter: ::core::ffi::c_int,
    mut TRAN_SCF_Iter_Band: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut time: ::core::ffi::c_double = 0.;
    match CGlobals::TRAN_Poisson_flag {
        1 => {
            time = TRAN_Poisson_FD(
                ReRhok,
                ImRhok,
                SCF_iter,
                TRAN_SCF_Iter_Band,
                SucceedReadingDMfile,
            );
        }
        2 => {
            time = TRAN_Poisson_FFT(ReRhok, ImRhok);
        }
        3 => {
            time = TRAN_Poisson_FDG(ReRhok, ImRhok);
        }
        _ => {}
    }
    return time;
}
unsafe extern "C" fn TRAN_Poisson_FFT(
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut MN1: ::core::ffi::c_int = 0;
    let mut LN: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut CN: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut time0: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut sk1: ::core::ffi::c_double = 0.;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut fac_invG2: ::core::ffi::c_double = 0.;
    let mut gateV: ::core::ffi::c_double = 0.;
    let mut cv: ::core::ffi::c_double = 0.;
    let mut cc: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut v: ::core::ffi::c_double = 0.;
    let mut v0: ::core::ffi::c_double = 0.;
    let mut v1: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Av_dVH0: ::core::ffi::c_double = 0.;
    let mut Av_dVH1: ::core::ffi::c_double = 0.;
    let mut MySum_dV0: ::core::ffi::c_double = 0.;
    let mut MySum_dV1: ::core::ffi::c_double = 0.;
    let mut Av_dVH_FFT0: ::core::ffi::c_double = 0.;
    let mut Av_dVH_FFT1: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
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
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        printf(
            b"<TRAN_Poisson_FFT>  Solving Poisson's equation...\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    FFT_Density(0 as ::core::ffi::c_int, ReRhok, ImRhok);
    tmp0 = 4.0f64 * PI
        / (CGlobals::Ngrid1 * CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
    N2D = CGlobals::Ngrid3 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid1;
    'port_c_scope_16532: {
        BN_CB = 0 as ::core::ffi::c_int;
        while BN_CB < CGlobals::My_NumGridB_CB {
            'port_c_scope_17500: {
                GN = BN_CB + GNs;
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
                fac_invG2 = tmp0 / (Gx * Gx + Gy * Gy + Gz * Gz);
                if k1 == 0 as ::core::ffi::c_int
                    && k2 == 0 as ::core::ffi::c_int
                    && k3 == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_17514: {
                        *ReRhok.offset(BN_CB as isize) = 0.0f64;
                        *ImRhok.offset(BN_CB as isize) = 0.0f64;
                    }
                } else {
                    'port_c_scope_17515: {
                        *ReRhok.offset(BN_CB as isize) *= fac_invG2;
                        *ImRhok.offset(BN_CB as isize) *= fac_invG2;
                    }
                }
            }
            BN_CB += 1;
        }
    }
    Get_Value_inReal(
        0 as ::core::ffi::c_int,
        CGlobals::dVHart_Grid_B,
        ::core::ptr::null_mut::<::core::ffi::c_double>(),
        ReRhok,
        ImRhok,
    );
    MySum_dV0 = 0.0f64;
    MySum_dV1 = 0.0f64;
    N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3;
    'port_c_scope_16538: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_17351: {
                GN = BN_AB + GNs;
                i = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid3);
                j = (GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3) / CGlobals::Ngrid3;
                k = GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3 - j * CGlobals::Ngrid3;
                if i == 0 as ::core::ffi::c_int {
                    MySum_dV0 += *CGlobals::dVHart_Grid_B.offset(BN_AB as isize);
                } else if i == CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                    MySum_dV1 += *CGlobals::dVHart_Grid_B.offset(BN_AB as isize);
                }
            }
            BN_AB += 1;
        }
    }
    MPI_Allreduce(
        &raw mut MySum_dV0 as *const ::core::ffi::c_void,
        &raw mut Av_dVH_FFT0 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    MPI_Allreduce(
        &raw mut MySum_dV1 as *const ::core::ffi::c_void,
        &raw mut Av_dVH_FFT1 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    Av_dVH0 = 0.0f64;
    Av_dVH1 = 0.0f64;
    'port_c_scope_16543: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::Ngrid2 {
            'port_c_scope_17225: {
                'port_c_scope_17226: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::Ngrid3 {
                        'port_c_scope_17230: {
                            MN1 = j * CGlobals::Ngrid3 + k;
                            Av_dVH0 += *CGlobals::dVHart_Grid_e[0 as ::core::ffi::c_int as usize]
                                .offset(MN1 as isize);
                            Av_dVH1 += *CGlobals::dVHart_Grid_e[1 as ::core::ffi::c_int as usize]
                                .offset(MN1 as isize);
                        }
                        k += 1;
                    }
                }
            }
            j += 1;
        }
    }
    Av_dVH_FFT0 = Av_dVH_FFT0 / (CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
    Av_dVH_FFT1 = Av_dVH_FFT1 / (CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
    Av_dVH0 = Av_dVH0 / (CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
    Av_dVH1 = Av_dVH1 / (CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
    if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
    {
        ip = 1 as ::core::ffi::c_int;
    } else if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
    {
        ip = 2 as ::core::ffi::c_int;
    } else if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
    {
        ip = 3 as ::core::ffi::c_int;
    }
    x0 = CGlobals::Grid_Origin[ip as usize];
    x1 = CGlobals::Ngrid1 as ::core::ffi::c_double
        * CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
        + CGlobals::Grid_Origin[ip as usize];
    N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3;
    v0 = Av_dVH0 - Av_dVH_FFT0;
    v1 = Av_dVH1 - Av_dVH_FFT1;
    'port_c_scope_16555: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_16894: {
                GN = BN_AB + GNs;
                i = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid3);
                j = (GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3) / CGlobals::Ngrid3;
                k = GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3 - j * CGlobals::Ngrid3;
                x = i as ::core::ffi::c_double
                    * CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
                    + CGlobals::Grid_Origin[ip as usize];
                v0 = Av_dVH0 - Av_dVH_FFT0;
                v1 = Av_dVH1 - Av_dVH_FFT1;
                a = (v1 - v0) / (x1 - x0);
                b = v0 - a * x0;
                v = a * x + b;
                *CGlobals::dVHart_Grid_B.offset(BN_AB as isize) += v;
            }
            BN_AB += 1;
        }
    }
    if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
    {
        ip = 1 as ::core::ffi::c_int;
    } else if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
    {
        ip = 2 as ::core::ffi::c_int;
    } else if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
    {
        ip = 3 as ::core::ffi::c_int;
    }
    cc = 0.0f64;
    'port_c_scope_16558: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Catomnum {
            'port_c_scope_16809: {
                cc += *(*CGlobals::Gxyz.offset((CGlobals::Latomnum + i) as isize))
                    .offset(ip as isize);
            }
            i += 1;
        }
    }
    cc /= CGlobals::Catomnum as ::core::ffi::c_double;
    a = 1.0f64
        * (fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][ip as usize])
            - fabs(CGlobals::Left_tv[1 as ::core::ffi::c_int as usize][ip as usize])
            - fabs(CGlobals::Right_tv[1 as ::core::ffi::c_int as usize][ip as usize]));
    N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3;
    'port_c_scope_16563: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_16593: {
                GN = BN_AB + GNs;
                i = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid3);
                j = (GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3) / CGlobals::Ngrid3;
                k = GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3 - j * CGlobals::Ngrid3;
                cv = i as ::core::ffi::c_double
                    * CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
                    + CGlobals::Grid_Origin[ip as usize];
                gateV = CGlobals::tran_gate_voltage[0 as ::core::ffi::c_int as usize]
                    * exp(-pow((cv - cc) / a, 8.0f64));
                *CGlobals::dVHart_Grid_B.offset(BN_AB as isize) += gateV;
            }
            BN_AB += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn TRAN_Poisson_FD(
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
    mut SCF_iter: ::core::ffi::c_int,
    mut TRAN_SCF_Iter_Band: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut sk1: ::core::ffi::c_double = 0.;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut da2: ::core::ffi::c_double = 0.;
    let mut Gpara2: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut cc: ::core::ffi::c_double = 0.;
    let mut cv: ::core::ffi::c_double = 0.;
    let mut gateV: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut DL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut D: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut DU: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut n: INTEGER = 0;
    let mut nrhs: INTEGER = 0;
    let mut ldb: INTEGER = 0;
    let mut info: INTEGER = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        printf(
            b"<TRAN_Poisson_FD>  Solving Poisson's equation...\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    DL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    D = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    DU = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    B = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid1 as size_t),
    ) as *mut dcomplex;
    etime = FFT2D_Density(0 as ::core::ffi::c_int, ReRhok, ImRhok);
    da2 = Dot_Product(
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    N2D = CGlobals::Ngrid3 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid1;
    'port_c_scope_17985: {
        BN_CB = 0 as ::core::ffi::c_int;
        while BN_CB < CGlobals::My_NumGridB_CB {
            'port_c_scope_19831: {
                GN = BN_CB + GNs;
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
                Gpara2 = Gx * Gx + Gy * Gy + Gz * Gz;
                'port_c_scope_19841: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                        'port_c_scope_20570: {
                            (*DL.offset(k1 as isize)).r = 1.0f64;
                            (*DL.offset(k1 as isize)).i = 0.0f64;
                            (*DU.offset(k1 as isize)).r = 1.0f64;
                            (*DU.offset(k1 as isize)).i = 0.0f64;
                        }
                        k1 += 1;
                    }
                }
                'port_c_scope_19842: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 - 0 as ::core::ffi::c_int {
                        'port_c_scope_20529: {
                            (*D.offset(k1 as isize)).r = -2.0f64 - da2 * Gpara2;
                            (*D.offset(k1 as isize)).i = 0.0f64;
                        }
                        k1 += 1;
                    }
                }
                if k2 == 0 as ::core::ffi::c_int && k3 == 0 as ::core::ffi::c_int {
                    'port_c_scope_20491: {
                        'port_c_scope_20492: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < CGlobals::Ngrid1 {
                                'port_c_scope_20496: {
                                    *ReRhok.offset((BN_CB + k1) as isize) *=
                                        CGlobals::TRAN_Poisson_Gpara_Scaling;
                                }
                                k1 += 1;
                            }
                        }
                    }
                }
                'port_c_scope_19844: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_20430: {
                            (*B.offset(k1 as isize)).r =
                                -4.0f64 * PI * da2 * *ReRhok.offset((BN_CB + k1) as isize);
                            (*B.offset(k1 as isize)).i =
                                -4.0f64 * PI * da2 * *ImRhok.offset((BN_CB + k1) as isize);
                        }
                        k1 += 1;
                    }
                }
                (*B.offset(0 as ::core::ffi::c_int as isize)).r -=
                    (*(*(*(*CGlobals::VHart_Boundary.offset(0 as ::core::ffi::c_int as isize))
                        .offset(
                            (CGlobals::Ngrid1_e[0 as ::core::ffi::c_int as usize]
                                - 1 as ::core::ffi::c_int) as isize,
                        ))
                    .offset(k2 as isize))
                    .offset(k3 as isize))
                    .r;
                (*B.offset(0 as ::core::ffi::c_int as isize)).i -=
                    (*(*(*(*CGlobals::VHart_Boundary.offset(0 as ::core::ffi::c_int as isize))
                        .offset(
                            (CGlobals::Ngrid1_e[0 as ::core::ffi::c_int as usize]
                                - 1 as ::core::ffi::c_int) as isize,
                        ))
                    .offset(k2 as isize))
                    .offset(k3 as isize))
                    .i;
                (*B.offset((CGlobals::Ngrid1 - 1 as ::core::ffi::c_int) as isize)).r -=
                    (*(*(*(*CGlobals::VHart_Boundary.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(k2 as isize))
                    .offset(k3 as isize))
                    .r;
                (*B.offset((CGlobals::Ngrid1 - 1 as ::core::ffi::c_int) as isize)).i -=
                    (*(*(*(*CGlobals::VHart_Boundary.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(k2 as isize))
                    .offset(k3 as isize))
                    .i;
                n = (CGlobals::Ngrid1 - 0 as ::core::ffi::c_int) as INTEGER;
                nrhs = 1 as ::core::ffi::c_int as INTEGER;
                ldb = (CGlobals::Ngrid1 - 0 as ::core::ffi::c_int) as INTEGER;
                zgtsv_(
                    &raw mut n,
                    &raw mut nrhs,
                    DL,
                    D,
                    DU,
                    B,
                    &raw mut ldb,
                    &raw mut info,
                );
                'port_c_scope_19853: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_20224: {
                            *ReRhok.offset((BN_CB + k1) as isize) = (*B.offset(k1 as isize)).r;
                            *ImRhok.offset((BN_CB + k1) as isize) = (*B.offset(k1 as isize)).i;
                        }
                        k1 += 1;
                    }
                }
                if CGlobals::TRAN_Band2NEGF_Hartree == 1 as ::core::ffi::c_int
                    && TRAN_SCF_Iter_Band < SCF_iter
                    && SCF_iter - TRAN_SCF_Iter_Band <= 5 as ::core::ffi::c_int
                    && SucceedReadingDMfile != 1 as ::core::ffi::c_int
                {
                    'port_c_scope_19856: {
                        let mut v0r: ::core::ffi::c_double = 0.;
                        let mut v0i: ::core::ffi::c_double = 0.;
                        let mut v1r: ::core::ffi::c_double = 0.;
                        let mut v1i: ::core::ffi::c_double = 0.;
                        let mut ar: ::core::ffi::c_double = 0.;
                        let mut br: ::core::ffi::c_double = 0.;
                        let mut ai: ::core::ffi::c_double = 0.;
                        let mut bi: ::core::ffi::c_double = 0.;
                        let mut vr: ::core::ffi::c_double = 0.;
                        let mut vi: ::core::ffi::c_double = 0.;
                        let mut coe0: ::core::ffi::c_double = 0.;
                        let mut coe1: ::core::ffi::c_double = 0.;
                        if SCF_iter - TRAN_SCF_Iter_Band == 1 as ::core::ffi::c_int {
                            'port_c_scope_20109: {
                                coe0 = 0.05f64;
                                coe1 = 0.95f64;
                            }
                        } else if SCF_iter - TRAN_SCF_Iter_Band == 2 as ::core::ffi::c_int {
                            'port_c_scope_20112: {
                                coe0 = 0.15f64;
                                coe1 = 0.85f64;
                            }
                        } else if SCF_iter - TRAN_SCF_Iter_Band == 3 as ::core::ffi::c_int {
                            'port_c_scope_20115: {
                                coe0 = 0.25f64;
                                coe1 = 0.75f64;
                            }
                        } else if SCF_iter - TRAN_SCF_Iter_Band == 4 as ::core::ffi::c_int {
                            'port_c_scope_20118: {
                                coe0 = 0.50f64;
                                coe1 = 0.50f64;
                            }
                        } else if SCF_iter - TRAN_SCF_Iter_Band == 5 as ::core::ffi::c_int {
                            'port_c_scope_20121: {
                                coe0 = 0.75f64;
                                coe1 = 0.25f64;
                            }
                        }
                        v0r = (*(*(*(*CGlobals::VHart_Boundary
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(
                            (CGlobals::Ngrid1_e[0 as ::core::ffi::c_int as usize]
                                - 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(k2 as isize))
                        .offset(k3 as isize))
                        .r;
                        v0i = (*(*(*(*CGlobals::VHart_Boundary
                            .offset(0 as ::core::ffi::c_int as isize))
                        .offset(
                            (CGlobals::Ngrid1_e[0 as ::core::ffi::c_int as usize]
                                - 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(k2 as isize))
                        .offset(k3 as isize))
                        .i;
                        v1r = (*(*(*(*CGlobals::VHart_Boundary
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .offset(k2 as isize))
                        .offset(k3 as isize))
                        .r;
                        v1i = (*(*(*(*CGlobals::VHart_Boundary
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize))
                        .offset(k2 as isize))
                        .offset(k3 as isize))
                        .i;
                        ar = (v1r - v0r)
                            / (CGlobals::Ngrid1 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
                        br = ar + v0r;
                        ai = (v1i - v0i)
                            / (CGlobals::Ngrid1 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
                        bi = ai + v0i;
                        'port_c_scope_19867: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < CGlobals::Ngrid1 {
                                'port_c_scope_19871: {
                                    vr = ar * k1 as ::core::ffi::c_double + br;
                                    vi = ai * k1 as ::core::ffi::c_double + bi;
                                    *ReRhok.offset((BN_CB + k1) as isize) =
                                        coe0 * *ReRhok.offset((BN_CB + k1) as isize) + coe1 * vr;
                                    *ImRhok.offset((BN_CB + k1) as isize) =
                                        coe0 * *ImRhok.offset((BN_CB + k1) as isize) + coe1 * vi;
                                }
                                k1 += 1;
                            }
                        }
                    }
                }
            }
            BN_CB += CGlobals::Ngrid1;
        }
    }
    Get_Value_inReal2D(
        0 as ::core::ffi::c_int,
        CGlobals::dVHart_Grid_B,
        ::core::ptr::null_mut::<::core::ffi::c_double>(),
        ReRhok,
        ImRhok,
    );
    if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
    {
        ip = 1 as ::core::ffi::c_int;
    } else if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
    {
        ip = 2 as ::core::ffi::c_int;
    } else if 0.1f64
        < fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
    {
        ip = 3 as ::core::ffi::c_int;
    }
    cc = 0.0f64;
    'port_c_scope_17989: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Catomnum {
            'port_c_scope_18264: {
                cc += *(*CGlobals::Gxyz.offset((CGlobals::Latomnum + i) as isize))
                    .offset(ip as isize);
            }
            i += 1;
        }
    }
    cc /= CGlobals::Catomnum as ::core::ffi::c_double;
    a = 1.0f64
        * (fabs(CGlobals::tv[1 as ::core::ffi::c_int as usize][ip as usize])
            - fabs(CGlobals::Left_tv[1 as ::core::ffi::c_int as usize][ip as usize])
            - fabs(CGlobals::Right_tv[1 as ::core::ffi::c_int as usize][ip as usize]));
    N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid3;
    'port_c_scope_17994: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_18051: {
                GN = BN_AB + GNs;
                i = GN / (CGlobals::Ngrid2 * CGlobals::Ngrid3);
                j = (GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3) / CGlobals::Ngrid3;
                k = GN - i * CGlobals::Ngrid2 * CGlobals::Ngrid3 - j * CGlobals::Ngrid3;
                cv = i as ::core::ffi::c_double
                    * CGlobals::length_gtv[1 as ::core::ffi::c_int as usize]
                    + CGlobals::Grid_Origin[ip as usize];
                gateV = CGlobals::tran_gate_voltage[0 as ::core::ffi::c_int as usize]
                    * exp(-pow((cv - cc) / a, 8.0f64));
                *CGlobals::dVHart_Grid_B.offset(BN_AB as isize) += gateV;
            }
            BN_AB += 1;
        }
    }
    free(DL as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(DU as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn FFT2D_Density(
    mut den_flag: ::core::ffi::c_int,
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut ReRhor: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ImRhor: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    if (4 as ::core::ffi::c_int) < den_flag {
        'port_c_scope_22692: {
            printf(
                b"invalid den_flag for FFT2D_Density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    ReRhor = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    ImRhor = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    match den_flag {
        0 => 'port_c_scope_22611: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22615: {
                    *ReRhor.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize)
                        + *(*CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize))
                            .offset(BN_AB as isize)
                        - 2.0f64 * *CGlobals::ADensity_Grid_B.offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        1 => 'port_c_scope_22572: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22576: {
                    *ReRhor.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        2 => 'port_c_scope_22533: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22537: {
                    *ReRhor.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        3 => 'port_c_scope_22495: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22499: {
                    *ReRhor.offset(BN_AB as isize) =
                        2.0f64 * *CGlobals::ADensity_Grid_B.offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        4 => 'port_c_scope_22448: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22452: {
                    *ReRhor.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(3 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                }
                BN_AB += 1;
            }
        }
        6 => 'port_c_scope_22406: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22410: {
                    *ReRhor.offset(BN_AB as isize) = *(*CGlobals::Vpot_Grid_B
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        7 => 'port_c_scope_22367: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22371: {
                    *ReRhor.offset(BN_AB as isize) = *(*CGlobals::Vpot_Grid_B
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        8 => 'port_c_scope_22319: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_22323: {
                    *ReRhor.offset(BN_AB as isize) = *(*CGlobals::Vpot_Grid_B
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhor.offset(BN_AB as isize) = *(*CGlobals::Vpot_Grid_B
                        .offset(3 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                }
                BN_AB += 1;
            }
        }
        5 | _ => {}
    }
    FFT2D_Poisson(ReRhor, ImRhor, ReRhok, ImRhok);
    tmp0 = 1.0f64 / (CGlobals::Ngrid3 * CGlobals::Ngrid2) as ::core::ffi::c_double;
    'port_c_scope_20879: {
        BN_CB = 0 as ::core::ffi::c_int;
        while BN_CB < CGlobals::My_NumGridB_CB {
            'port_c_scope_20919: {
                *ReRhok.offset(BN_CB as isize) *= tmp0;
                *ImRhok.offset(BN_CB as isize) *= tmp0;
            }
            BN_CB += 1;
        }
    }
    free(ReRhor as *mut ::core::ffi::c_void);
    free(ImRhor as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
#[no_mangle]
pub unsafe extern "C" fn FFT2D_Poisson(
    mut ReRhor: *mut ::core::ffi::c_double,
    mut ImRhor: *mut ::core::ffi::c_double,
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut BN_CA: ::core::ffi::c_int = 0;
    let mut array0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut array1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Stime_proc: ::core::ffi::c_double = 0.;
    let mut Etime_proc: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut r#in: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut out: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut p: fftw_plan = ::core::ptr::null_mut::<fftw_plan_s>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    r#in = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    out = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime_proc);
    }
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid3,
        r#in,
        out,
        -(1 as ::core::ffi::c_int),
        FFTW_ESTIMATE,
    );
    'port_c_scope_20990: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_22112: {
                'port_c_scope_22113: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_22174: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                *ReRhor.offset((BN_AB + i) as isize);
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                *ImRhor.offset((BN_AB + i) as isize);
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_22115: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_22119: {
                            *ReRhor.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            *ImRhor.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            BN_AB += CGlobals::Ngrid3;
        }
    }
    fftw_destroy_plan(p);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_22082: {
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time FFT-C  = %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_22066: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Stime_proc);
        }
    }
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Snd_Grid_B_AB2CA as size_t),
    ) as *mut ::core::ffi::c_double;
    array1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Rcv_Grid_B_AB2CA as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_20996: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21697: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_21702: {
                        'port_c_scope_21774: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDS as isize) {
                                'port_c_scope_21943: {
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2CA
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    *array0.offset((2 as ::core::ffi::c_int * i) as isize) =
                                        *ReRhor.offset(BN_AB as isize);
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *ImRhor.offset(BN_AB as isize);
                                }
                                i += 1;
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_21899: {
                                MPI_Isend(
                                    array0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDS as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_21857: {
                                MPI_Recv(
                                    array1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDR as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                        'port_c_scope_21778: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDR as isize) {
                                'port_c_scope_21782: {
                                    BN_CA = *(*CGlobals::Index_Rcv_Grid_B_AB2CA
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_CA as isize) =
                                        *array1.offset((2 as ::core::ffi::c_int * i) as isize);
                                    *ImRhok.offset(BN_CA as isize) = *array1.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_21703: {
                        'port_c_scope_21704: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDR as isize) {
                                'port_c_scope_21708: {
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2CA
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    BN_CA = *(*CGlobals::Index_Rcv_Grid_B_AB2CA
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_CA as isize) = *ReRhor.offset(BN_AB as isize);
                                    *ImRhok.offset(BN_CA as isize) = *ImRhor.offset(BN_AB as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(array1 as *mut ::core::ffi::c_void);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_21654: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time MPI: AB to CB = %15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime_proc);
    }
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid2,
        r#in,
        out,
        -(1 as ::core::ffi::c_int),
        FFTW_ESTIMATE,
    );
    'port_c_scope_21002: {
        BN_CA = 0 as ::core::ffi::c_int;
        while BN_CA < CGlobals::My_NumGridB_CA {
            'port_c_scope_21508: {
                'port_c_scope_21509: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_21570: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                *ReRhok.offset((BN_CA + i) as isize);
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                *ImRhok.offset((BN_CA + i) as isize);
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_21511: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_21515: {
                            *ReRhor.offset((BN_CA + i) as isize) =
                                (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            *ImRhor.offset((BN_CA + i) as isize) =
                                (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            BN_CA += CGlobals::Ngrid2;
        }
    }
    fftw_destroy_plan(p);
    fftw_cleanup();
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_21473: {
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time FFT-B  = %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_21457: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Stime_proc);
        }
    }
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Snd_Grid_B_CA2CB as size_t),
    ) as *mut ::core::ffi::c_double;
    array1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Rcv_Grid_B_CA2CB as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_21009: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21078: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_21083: {
                        'port_c_scope_21159: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDS as isize) {
                                'port_c_scope_21332: {
                                    BN_CA = *(*CGlobals::Index_Snd_Grid_B_CA2CB
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    *array0.offset((2 as ::core::ffi::c_int * i) as isize) =
                                        *ReRhor.offset(BN_CA as isize);
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *ImRhor.offset(BN_CA as isize);
                                }
                                i += 1;
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_21288: {
                                MPI_Isend(
                                    array0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDS as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_21244: {
                                MPI_Recv(
                                    array1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDR as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                        'port_c_scope_21163: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDR as isize) {
                                'port_c_scope_21167: {
                                    BN_CB = *(*CGlobals::Index_Rcv_Grid_B_CA2CB
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_CB as isize) =
                                        *array1.offset((2 as ::core::ffi::c_int * i) as isize);
                                    *ImRhok.offset(BN_CB as isize) = *array1.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_21084: {
                        'port_c_scope_21085: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDR as isize) {
                                'port_c_scope_21089: {
                                    BN_CA = *(*CGlobals::Index_Snd_Grid_B_CA2CB
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    BN_CB = *(*CGlobals::Index_Rcv_Grid_B_CA2CB
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_CB as isize) = *ReRhor.offset(BN_CA as isize);
                                    *ImRhok.offset(BN_CB as isize) = *ImRhor.offset(BN_CA as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(array1 as *mut ::core::ffi::c_void);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_21030: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time MPI: CA to CB = %15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    fftw_free(r#in as *mut ::core::ffi::c_void);
    fftw_free(out as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Inverse_FFT2D_Poisson(
    mut ReRhor: *mut ::core::ffi::c_double,
    mut ImRhor: *mut ::core::ffi::c_double,
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut BN_CA: ::core::ffi::c_int = 0;
    let mut array0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut array1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Stime_proc: ::core::ffi::c_double = 0.;
    let mut Etime_proc: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut r#in: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut out: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut p: fftw_plan = ::core::ptr::null_mut::<fftw_plan_s>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    r#in = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    out = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_19749: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Stime_proc);
        }
    }
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Rcv_Grid_B_CA2CB as size_t),
    ) as *mut ::core::ffi::c_double;
    array1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Snd_Grid_B_CA2CB as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_18498: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19380: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_19385: {
                        'port_c_scope_19457: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDS as isize) {
                                'port_c_scope_19626: {
                                    BN_CB = *(*CGlobals::Index_Rcv_Grid_B_CA2CB
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    *array0.offset((2 as ::core::ffi::c_int * i) as isize) =
                                        *ReRhok.offset(BN_CB as isize);
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *ImRhok.offset(BN_CB as isize);
                                }
                                i += 1;
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19582: {
                                MPI_Isend(
                                    array0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDS as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19540: {
                                MPI_Recv(
                                    array1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDR as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_CA2CB.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                        'port_c_scope_19461: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDR as isize) {
                                'port_c_scope_19465: {
                                    BN_CA = *(*CGlobals::Index_Snd_Grid_B_CA2CB
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhor.offset(BN_CA as isize) =
                                        *array1.offset((2 as ::core::ffi::c_int * i) as isize);
                                    *ImRhor.offset(BN_CA as isize) = *array1.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_19386: {
                        'port_c_scope_19387: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_CA2CB.offset(IDR as isize) {
                                'port_c_scope_19391: {
                                    BN_CB = *(*CGlobals::Index_Rcv_Grid_B_CA2CB
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    BN_CA = *(*CGlobals::Index_Snd_Grid_B_CA2CB
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhor.offset(BN_CA as isize) = *ReRhok.offset(BN_CB as isize);
                                    *ImRhor.offset(BN_CA as isize) = *ImRhok.offset(BN_CB as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(array1 as *mut ::core::ffi::c_void);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_19337: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time MPI: CB to CA = %15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime_proc);
    }
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid2,
        r#in,
        out,
        1 as ::core::ffi::c_int,
        FFTW_ESTIMATE,
    );
    'port_c_scope_18504: {
        BN_CA = 0 as ::core::ffi::c_int;
        while BN_CA < CGlobals::My_NumGridB_CA {
            'port_c_scope_19192: {
                'port_c_scope_19193: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_19254: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                *ReRhor.offset((BN_CA + i) as isize);
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                *ImRhor.offset((BN_CA + i) as isize);
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_19195: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_19199: {
                            *ReRhor.offset((BN_CA + i) as isize) =
                                (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            *ImRhor.offset((BN_CA + i) as isize) =
                                (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            BN_CA += CGlobals::Ngrid2;
        }
    }
    fftw_destroy_plan(p);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_19162: {
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time Inverse FFT-B  = %15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_19146: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Stime_proc);
        }
    }
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Rcv_Grid_B_AB2CA as size_t),
    ) as *mut ::core::ffi::c_double;
    array1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Snd_Grid_B_AB2CA as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_18510: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_18769: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_18774: {
                        'port_c_scope_18848: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDS as isize) {
                                'port_c_scope_19021: {
                                    BN_CA = *(*CGlobals::Index_Rcv_Grid_B_AB2CA
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    *array0.offset((2 as ::core::ffi::c_int * i) as isize) =
                                        *ReRhor.offset(BN_CA as isize);
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *ImRhor.offset(BN_CA as isize);
                                }
                                i += 1;
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_18977: {
                                MPI_Isend(
                                    array0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDS as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_18933: {
                                MPI_Recv(
                                    array1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDR as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_AB2CA.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                        'port_c_scope_18852: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDR as isize) {
                                'port_c_scope_18856: {
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2CA
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_AB as isize) =
                                        *array1.offset((2 as ::core::ffi::c_int * i) as isize);
                                    *ImRhok.offset(BN_AB as isize) = *array1.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_18775: {
                        'port_c_scope_18776: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_AB2CA.offset(IDR as isize) {
                                'port_c_scope_18780: {
                                    BN_CA = *(*CGlobals::Index_Rcv_Grid_B_AB2CA
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2CA
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_AB as isize) = *ReRhor.offset(BN_CA as isize);
                                    *ImRhok.offset(BN_AB as isize) = *ImRhor.offset(BN_CA as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(array1 as *mut ::core::ffi::c_void);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_18723: {
            MPI_Barrier(CGlobals::mpi_comm_level1);
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time MPI: CA to AB = %15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime_proc);
    }
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid3,
        r#in,
        out,
        1 as ::core::ffi::c_int,
        FFTW_ESTIMATE,
    );
    'port_c_scope_18516: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_18576: {
                'port_c_scope_18577: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_18640: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                *ReRhok.offset((BN_AB + i) as isize);
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                *ImRhok.offset((BN_AB + i) as isize);
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_18579: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_18583: {
                            *ReRhor.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            *ImRhor.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            BN_AB += CGlobals::Ngrid3;
        }
    }
    fftw_destroy_plan(p);
    fftw_cleanup();
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_18537: {
            dtime(&raw mut Etime_proc);
            printf(
                b"myid=%2d  Time Inverse FFT-C  = %15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                Etime_proc - Stime_proc,
            );
        }
    }
    fftw_free(r#in as *mut ::core::ffi::c_void);
    fftw_free(out as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Get_Value_inReal2D(
    mut complex_flag: ::core::ffi::c_int,
    mut ReVr: *mut ::core::ffi::c_double,
    mut ImVr: *mut ::core::ffi::c_double,
    mut ReVk: *mut ::core::ffi::c_double,
    mut ImVk: *mut ::core::ffi::c_double,
) {
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut ReTmpr: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ImTmpr: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    ReTmpr = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    ImTmpr = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
    ) as *mut ::core::ffi::c_double;
    Inverse_FFT2D_Poisson(ReTmpr, ImTmpr, ReVk, ImVk);
    if complex_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_18389: {
            'port_c_scope_18436: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_18440: {
                        *ReVr.offset(BN_AB as isize) = *ReTmpr.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
        }
    } else if complex_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_18392: {
            'port_c_scope_18393: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_18397: {
                        *ReVr.offset(BN_AB as isize) = *ReTmpr.offset(BN_AB as isize);
                        *ImVr.offset(BN_AB as isize) = *ImTmpr.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
        }
    }
    free(ReTmpr as *mut ::core::ffi::c_void);
    free(ImTmpr as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_Poisson_FDG(
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut My_NumGridB_C: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut ReRhok_C: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ImRhok_C: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut VHart_Boundary_a: *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut VHart_Boundary_b: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut IPIV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut ku1: ::core::ffi::c_int = 0;
    let mut ku2: ::core::ffi::c_int = 0;
    let mut kl1: ::core::ffi::c_int = 0;
    let mut kl2: ::core::ffi::c_int = 0;
    let mut array0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut array1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut BN_C: ::core::ffi::c_int = 0;
    let mut da2: ::core::ffi::c_double = 0.;
    let mut db2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut Gpara2: ::core::ffi::c_double = 0.;
    let mut n: INTEGER = 0;
    let mut nrhs: INTEGER = 0;
    let mut lda: INTEGER = 0;
    let mut ldb: INTEGER = 0;
    let mut info: INTEGER = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        printf(
            b"<TRAN_Poisson_FDG>  Solving Poisson's equation...\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    N2D = CGlobals::Ngrid1 * CGlobals::Ngrid2;
    My_NumGridB_C = ((myid + 1 as ::core::ffi::c_int) * CGlobals::Ngrid3 + numprocs
        - 1 as ::core::ffi::c_int)
        / numprocs
        * N2D
        - (myid * CGlobals::Ngrid3 + numprocs - 1 as ::core::ffi::c_int) / numprocs * N2D;
    ReRhok_C = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(My_NumGridB_C as size_t),
    ) as *mut ::core::ffi::c_double;
    ImRhok_C = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(My_NumGridB_C as size_t),
    ) as *mut ::core::ffi::c_double;
    A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Ngrid1 as size_t)
            .wrapping_mul(CGlobals::Ngrid2 as size_t)
            .wrapping_mul(CGlobals::Ngrid1 as size_t)
            .wrapping_mul(CGlobals::Ngrid2 as size_t),
    ) as *mut dcomplex;
    B = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Ngrid1 as size_t)
            .wrapping_mul(CGlobals::Ngrid2 as size_t),
    ) as *mut dcomplex;
    IPIV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Ngrid1 as size_t)
            .wrapping_mul(CGlobals::Ngrid2 as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::VHart_Boundary_G[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid3 as size_t),
    ) as *mut dcomplex;
    CGlobals::VHart_Boundary_G[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid3 as size_t),
    ) as *mut dcomplex;
    VHart_Boundary_a =
        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(2 as size_t))
            as *mut *mut *mut dcomplex;
    let fresh0 = &raw mut *VHart_Boundary_a.offset(0 as ::core::ffi::c_int as isize);
    *fresh0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid2 as size_t),
    ) as *mut *mut dcomplex;
    let fresh1 = &raw mut *VHart_Boundary_a.offset(1 as ::core::ffi::c_int as isize);
    *fresh1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid2 as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_12571: {
        k2 = 0 as ::core::ffi::c_int;
        while k2 < CGlobals::Ngrid2 {
            'port_c_scope_16219: {
                let fresh2 = &raw mut *(*VHart_Boundary_a.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k2 as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::Ngrid3 as size_t),
                ) as *mut dcomplex;
                let fresh3 = &raw mut *(*VHart_Boundary_a.offset(1 as ::core::ffi::c_int as isize))
                    .offset(k2 as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::Ngrid3 as size_t),
                ) as *mut dcomplex;
            }
            k2 += 1;
        }
    }
    VHart_Boundary_b =
        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(2 as size_t))
            as *mut *mut dcomplex;
    let fresh4 = &raw mut *VHart_Boundary_b.offset(0 as ::core::ffi::c_int as isize);
    *fresh4 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid3 as size_t),
    ) as *mut dcomplex;
    let fresh5 = &raw mut *VHart_Boundary_b.offset(1 as ::core::ffi::c_int as isize);
    *fresh5 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(CGlobals::Ngrid3 as size_t),
    ) as *mut dcomplex;
    'port_c_scope_12575: {
        k3 = 0 as ::core::ffi::c_int;
        while k3 < CGlobals::Ngrid3 {
            'port_c_scope_16112: {
                (*CGlobals::VHart_Boundary_G[0 as ::core::ffi::c_int as usize]
                    .offset(k3 as isize))
                .r = CGlobals::tran_gate_voltage[0 as ::core::ffi::c_int as usize];
                (*CGlobals::VHart_Boundary_G[0 as ::core::ffi::c_int as usize]
                    .offset(k3 as isize))
                .i = 0.0f64;
                (*CGlobals::VHart_Boundary_G[1 as ::core::ffi::c_int as usize]
                    .offset(k3 as isize))
                .r = CGlobals::tran_gate_voltage[1 as ::core::ffi::c_int as usize];
                (*CGlobals::VHart_Boundary_G[1 as ::core::ffi::c_int as usize]
                    .offset(k3 as isize))
                .i = 0.0f64;
            }
            k3 += 1;
        }
    }
    etime = FFT1D_Density(
        0 as ::core::ffi::c_int,
        ReRhok,
        ImRhok,
        VHart_Boundary_a,
        VHart_Boundary_b,
    );
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Snd_Grid_B_AB2C as size_t),
    ) as *mut ::core::ffi::c_double;
    array1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Rcv_Grid_B_AB2C as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_12579: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_14518: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_14523: {
                        'port_c_scope_14594: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDS as isize) {
                                'port_c_scope_14763: {
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2C
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    *array0.offset((2 as ::core::ffi::c_int * i) as isize) =
                                        *ReRhok.offset(BN_AB as isize);
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *ImRhok.offset(BN_AB as isize);
                                }
                                i += 1;
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_14719: {
                                MPI_Isend(
                                    array0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDS as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_14677: {
                                MPI_Recv(
                                    array1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDR as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                        'port_c_scope_14598: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDR as isize) {
                                'port_c_scope_14602: {
                                    BN_C = *(*CGlobals::Index_Rcv_Grid_B_AB2C.offset(IDR as isize))
                                        .offset(i as isize);
                                    *ReRhok_C.offset(BN_C as isize) =
                                        *array1.offset((2 as ::core::ffi::c_int * i) as isize);
                                    *ImRhok_C.offset(BN_C as isize) = *array1.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_14524: {
                        'port_c_scope_14525: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDR as isize) {
                                'port_c_scope_14529: {
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2C
                                        .offset(IDS as isize))
                                    .offset(i as isize);
                                    BN_C = *(*CGlobals::Index_Rcv_Grid_B_AB2C.offset(IDR as isize))
                                        .offset(i as isize);
                                    *ReRhok_C.offset(BN_C as isize) =
                                        *ReRhok.offset(BN_AB as isize);
                                    *ImRhok_C.offset(BN_C as isize) =
                                        *ImRhok.offset(BN_AB as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(array1 as *mut ::core::ffi::c_void);
    da2 = Dot_Product(
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    db2 = Dot_Product(
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    GNs = (myid * CGlobals::Ngrid3 + numprocs - 1 as ::core::ffi::c_int) / numprocs * N2D;
    'port_c_scope_12585: {
        BN_C = 0 as ::core::ffi::c_int;
        while BN_C < My_NumGridB_C {
            'port_c_scope_13523: {
                GN = BN_C + GNs;
                k3 = GN / N2D;
                if k3 < CGlobals::Ngrid3 / 2 as ::core::ffi::c_int {
                    sk3 = k3 as ::core::ffi::c_double;
                } else {
                    sk3 = (k3 - CGlobals::Ngrid3) as ::core::ffi::c_double;
                }
                Gx = sk3
                    * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
                Gy = sk3
                    * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
                Gz = sk3
                    * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
                Gpara2 = Gx * Gx + Gy * Gy + Gz * Gz;
                'port_c_scope_13531: {
                    k = 0 as ::core::ffi::c_int;
                    while k < N2D {
                        'port_c_scope_14288: {
                            'port_c_scope_14289: {
                                i = 0 as ::core::ffi::c_int;
                                while i < N2D {
                                    'port_c_scope_14293: {
                                        (*A.offset((k * N2D + i) as isize)).r = 0.0f64;
                                        (*A.offset((k * N2D + i) as isize)).i = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
                'port_c_scope_13532: {
                    k = 0 as ::core::ffi::c_int;
                    while k < N2D {
                        'port_c_scope_14233: {
                            (*A.offset((k * N2D + k) as isize)).r =
                                -2.0f64 / da2 - 2.0f64 / db2 - Gpara2;
                            (*A.offset((k * N2D + k) as isize)).i = 0.0f64;
                        }
                        k += 1;
                    }
                }
                'port_c_scope_13533: {
                    k2 = 0 as ::core::ffi::c_int;
                    while k2 < CGlobals::Ngrid2 {
                        'port_c_scope_13955: {
                            'port_c_scope_13956: {
                                k1 = 0 as ::core::ffi::c_int;
                                while k1 < CGlobals::Ngrid1 {
                                    'port_c_scope_13960: {
                                        k = k1 * CGlobals::Ngrid2 + k2;
                                        ku1 =
                                            (k1 + 1 as ::core::ffi::c_int) * CGlobals::Ngrid2 + k2;
                                        kl1 =
                                            (k1 - 1 as ::core::ffi::c_int) * CGlobals::Ngrid2 + k2;
                                        ku2 = k1 * CGlobals::Ngrid2 + k2 + 1 as ::core::ffi::c_int;
                                        kl2 = k1 * CGlobals::Ngrid2 + k2 - 1 as ::core::ffi::c_int;
                                        if k1 != 0 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + kl1) as isize)).r = 1.0f64 / da2;
                                        }
                                        if k1 != 0 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + kl1) as isize)).i = 0.0f64;
                                        }
                                        if k1 != CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + ku1) as isize)).r = 1.0f64 / da2;
                                        }
                                        if k1 != CGlobals::Ngrid1 - 1 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + ku1) as isize)).i = 0.0f64;
                                        }
                                        if k2 != 0 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + kl2) as isize)).r = 1.0f64 / db2;
                                        }
                                        if k2 != 0 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + kl2) as isize)).i = 0.0f64;
                                        }
                                        if k2 != CGlobals::Ngrid2 - 1 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + ku2) as isize)).r = 1.0f64 / db2;
                                        }
                                        if k2 != CGlobals::Ngrid2 - 1 as ::core::ffi::c_int {
                                            (*A.offset((k * N2D + ku2) as isize)).i = 0.0f64;
                                        }
                                    }
                                    k1 += 1;
                                }
                            }
                        }
                        k2 += 1;
                    }
                }
                'port_c_scope_13534: {
                    k = 0 as ::core::ffi::c_int;
                    while k < N2D {
                        'port_c_scope_13898: {
                            (*B.offset(k as isize)).r =
                                -4.0f64 * PI * *ReRhok_C.offset((BN_C + k) as isize);
                            (*B.offset(k as isize)).i =
                                -4.0f64 * PI * *ImRhok_C.offset((BN_C + k) as isize);
                        }
                        k += 1;
                    }
                }
                'port_c_scope_13535: {
                    k2 = 0 as ::core::ffi::c_int;
                    while k2 < CGlobals::Ngrid2 {
                        'port_c_scope_13766: {
                            k = k2;
                            (*B.offset(k as isize)).r -= (*(*(*VHart_Boundary_a
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(k2 as isize))
                            .offset(k3 as isize))
                            .r / da2;
                            (*B.offset(k as isize)).i -= (*(*(*VHart_Boundary_a
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(k2 as isize))
                            .offset(k3 as isize))
                            .i / da2;
                            k = (CGlobals::Ngrid1 - 1 as ::core::ffi::c_int) * CGlobals::Ngrid2
                                + k2;
                            (*B.offset(k as isize)).r -= (*(*(*VHart_Boundary_a
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(k2 as isize))
                            .offset(k3 as isize))
                            .r / da2;
                            (*B.offset(k as isize)).i -= (*(*(*VHart_Boundary_a
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(k2 as isize))
                            .offset(k3 as isize))
                            .i / da2;
                        }
                        k2 += 1;
                    }
                }
                'port_c_scope_13536: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_13646: {
                            k = k1 * CGlobals::Ngrid2;
                            (*B.offset(k as isize)).r -= (*(*VHart_Boundary_b
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(k3 as isize))
                            .r / db2;
                            (*B.offset(k as isize)).i -= (*(*VHart_Boundary_b
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(k3 as isize))
                            .i / db2;
                            k = k1 * CGlobals::Ngrid2 + CGlobals::Ngrid2 - 1 as ::core::ffi::c_int;
                            (*B.offset(k as isize)).r -= (*(*VHart_Boundary_b
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(k3 as isize))
                            .r / db2;
                            (*B.offset(k as isize)).i -= (*(*VHart_Boundary_b
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(k3 as isize))
                            .i / db2;
                        }
                        k1 += 1;
                    }
                }
                n = N2D as INTEGER;
                nrhs = 1 as ::core::ffi::c_int as INTEGER;
                lda = n;
                ldb = n;
                zgesv_(
                    &raw mut n,
                    &raw mut nrhs,
                    A,
                    &raw mut lda,
                    IPIV as *mut INTEGER,
                    B,
                    &raw mut ldb,
                    &raw mut info,
                );
                'port_c_scope_13542: {
                    k = 0 as ::core::ffi::c_int;
                    while k < N2D {
                        'port_c_scope_13546: {
                            *ReRhok_C.offset((BN_C + k) as isize) = (*B.offset(k as isize)).r;
                            *ImRhok_C.offset((BN_C + k) as isize) = (*B.offset(k as isize)).i;
                        }
                        k += 1;
                    }
                }
            }
            BN_C += N2D;
        }
    }
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Rcv_Grid_B_AB2C as size_t),
    ) as *mut ::core::ffi::c_double;
    array1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(CGlobals::Max_Num_Snd_Grid_B_AB2C as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_12588: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_13134: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_13139: {
                        'port_c_scope_13215: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDS as isize) {
                                'port_c_scope_13394: {
                                    BN_C = *(*CGlobals::Index_Rcv_Grid_B_AB2C.offset(IDS as isize))
                                        .offset(i as isize);
                                    *array0.offset((2 as ::core::ffi::c_int * i) as isize) =
                                        *ReRhok_C.offset(BN_C as isize);
                                    *array0.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = *ImRhok_C.offset(BN_C as isize);
                                }
                                i += 1;
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_13349: {
                                MPI_Isend(
                                    array0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDS as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_13301: {
                                MPI_Recv(
                                    array1.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDR as isize)
                                        * 2 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                            }
                        }
                        if *CGlobals::Num_Rcv_Grid_B_AB2C.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                        'port_c_scope_13219: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDR as isize) {
                                'port_c_scope_13223: {
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2C
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_AB as isize) =
                                        *array1.offset((2 as ::core::ffi::c_int * i) as isize);
                                    *ImRhok.offset(BN_AB as isize) = *array1.offset(
                                        (2 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_13140: {
                        'port_c_scope_13141: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Num_Snd_Grid_B_AB2C.offset(IDR as isize) {
                                'port_c_scope_13145: {
                                    BN_C = *(*CGlobals::Index_Rcv_Grid_B_AB2C.offset(IDS as isize))
                                        .offset(i as isize);
                                    BN_AB = *(*CGlobals::Index_Snd_Grid_B_AB2C
                                        .offset(IDR as isize))
                                    .offset(i as isize);
                                    *ReRhok.offset(BN_AB as isize) =
                                        *ReRhok_C.offset(BN_C as isize);
                                    *ImRhok.offset(BN_AB as isize) =
                                        *ImRhok_C.offset(BN_C as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(array1 as *mut ::core::ffi::c_void);
    Get_Value_inReal1D(
        0 as ::core::ffi::c_int,
        CGlobals::dVHart_Grid_B,
        ::core::ptr::null_mut::<::core::ffi::c_double>(),
        ReRhok,
        ImRhok,
    );
    free(ReRhok_C as *mut ::core::ffi::c_void);
    free(ImRhok_C as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(IPIV as *mut ::core::ffi::c_void);
    free(CGlobals::VHart_Boundary_G[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(CGlobals::VHart_Boundary_G[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(*VHart_Boundary_b.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*VHart_Boundary_b.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    'port_c_scope_12601: {
        k2 = 0 as ::core::ffi::c_int;
        while k2 < CGlobals::Ngrid2 {
            'port_c_scope_12650: {
                free(
                    *(*VHart_Boundary_a.offset(0 as ::core::ffi::c_int as isize))
                        .offset(k2 as isize) as *mut ::core::ffi::c_void,
                );
                free(
                    *(*VHart_Boundary_a.offset(1 as ::core::ffi::c_int as isize))
                        .offset(k2 as isize) as *mut ::core::ffi::c_void,
                );
            }
            k2 += 1;
        }
    }
    free(*VHart_Boundary_a.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    free(*VHart_Boundary_a.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn FFT1D_Density(
    mut den_flag: ::core::ffi::c_int,
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
    mut VHart_Boundary_a: *mut *mut *mut dcomplex,
    mut VHart_Boundary_b: *mut *mut dcomplex,
) -> ::core::ffi::c_double {
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    if (4 as ::core::ffi::c_int) < den_flag {
        'port_c_scope_16063: {
            printf(
                b"invalid den_flag for FFT1D_Density\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    match den_flag {
        0 => 'port_c_scope_16004: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_16008: {
                    *ReRhok.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize)
                        + *(*CGlobals::Density_Grid_B.offset(1 as ::core::ffi::c_int as isize))
                            .offset(BN_AB as isize)
                        - 2.0f64 * *CGlobals::ADensity_Grid_B.offset(BN_AB as isize);
                    *ImRhok.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        1 => 'port_c_scope_15965: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_15969: {
                    *ReRhok.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(0 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhok.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        2 => 'port_c_scope_15926: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_15930: {
                    *ReRhok.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhok.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        3 => 'port_c_scope_15888: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_15892: {
                    *ReRhok.offset(BN_AB as isize) =
                        2.0f64 * *CGlobals::ADensity_Grid_B.offset(BN_AB as isize);
                    *ImRhok.offset(BN_AB as isize) = 0.0f64;
                }
                BN_AB += 1;
            }
        }
        4 => 'port_c_scope_15841: {
            BN_AB = 0 as ::core::ffi::c_int;
            while BN_AB < CGlobals::My_NumGridB_AB {
                'port_c_scope_15845: {
                    *ReRhok.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                    *ImRhok.offset(BN_AB as isize) = *(*CGlobals::Density_Grid_B
                        .offset(3 as ::core::ffi::c_int as isize))
                    .offset(BN_AB as isize);
                }
                BN_AB += 1;
            }
        }
        _ => {}
    }
    FFT1D_Poisson(ReRhok, ImRhok, VHart_Boundary_a, VHart_Boundary_b);
    tmp0 = 1.0f64 / CGlobals::Ngrid3 as ::core::ffi::c_double;
    'port_c_scope_14920: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_15011: {
                *ReRhok.offset(BN_AB as isize) *= tmp0;
                *ImRhok.offset(BN_AB as isize) *= tmp0;
            }
            BN_AB += 1;
        }
    }
    'port_c_scope_14921: {
        k3 = 0 as ::core::ffi::c_int;
        while k3 < CGlobals::Ngrid3 {
            'port_c_scope_14945: {
                (*(*VHart_Boundary_b.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k3 as isize))
                .r *= tmp0;
                (*(*VHart_Boundary_b.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k3 as isize))
                .i *= tmp0;
                (*(*VHart_Boundary_b.offset(1 as ::core::ffi::c_int as isize))
                    .offset(k3 as isize))
                .r *= tmp0;
                (*(*VHart_Boundary_b.offset(1 as ::core::ffi::c_int as isize))
                    .offset(k3 as isize))
                .i *= tmp0;
            }
            k3 += 1;
        }
    }
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn FFT1D_Poisson(
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
    mut VHart_Boundary_a: *mut *mut *mut dcomplex,
    mut VHart_Boundary_b: *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut r#in: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut out: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut p: fftw_plan = ::core::ptr::null_mut::<fftw_plan_s>();
    r#in = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    out = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid3,
        r#in,
        out,
        -(1 as ::core::ffi::c_int),
        FFTW_ESTIMATE,
    );
    'port_c_scope_15073: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_15663: {
                'port_c_scope_15664: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_15726: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                *ReRhok.offset((BN_AB + i) as isize);
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                *ImRhok.offset((BN_AB + i) as isize);
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_15666: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_15670: {
                            *ReRhok.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            *ImRhok.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            BN_AB += CGlobals::Ngrid3;
        }
    }
    'port_c_scope_15074: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Ngrid3 {
            'port_c_scope_15611: {
                (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                    (*CGlobals::VHart_Boundary_G[0 as ::core::ffi::c_int as usize]
                        .offset(i as isize))
                    .r;
                (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                    (*CGlobals::VHart_Boundary_G[0 as ::core::ffi::c_int as usize]
                        .offset(i as isize))
                    .i;
            }
            i += 1;
        }
    }
    fftw_execute(p);
    'port_c_scope_15076: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Ngrid3 {
            'port_c_scope_15554: {
                (*(*VHart_Boundary_b.offset(0 as ::core::ffi::c_int as isize))
                    .offset(i as isize))
                .r = (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                (*(*VHart_Boundary_b.offset(0 as ::core::ffi::c_int as isize))
                    .offset(i as isize))
                .i = (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
            }
            i += 1;
        }
    }
    'port_c_scope_15077: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Ngrid3 {
            'port_c_scope_15502: {
                (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                    (*CGlobals::VHart_Boundary_G[1 as ::core::ffi::c_int as usize]
                        .offset(i as isize))
                    .r;
                (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                    (*CGlobals::VHart_Boundary_G[1 as ::core::ffi::c_int as usize]
                        .offset(i as isize))
                    .i;
            }
            i += 1;
        }
    }
    fftw_execute(p);
    'port_c_scope_15079: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Ngrid3 {
            'port_c_scope_15445: {
                (*(*VHart_Boundary_b.offset(1 as ::core::ffi::c_int as isize))
                    .offset(i as isize))
                .r = (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                (*(*VHart_Boundary_b.offset(1 as ::core::ffi::c_int as isize))
                    .offset(i as isize))
                .i = (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
            }
            i += 1;
        }
    }
    fftw_destroy_plan(p);
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid2,
        r#in,
        out,
        1 as ::core::ffi::c_int,
        FFTW_ESTIMATE,
    );
    'port_c_scope_15082: {
        k3 = 0 as ::core::ffi::c_int;
        while k3 < CGlobals::Ngrid3 {
            'port_c_scope_15264: {
                'port_c_scope_15265: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_15336: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                (*(*(*(*CGlobals::VHart_Boundary
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(
                                    (CGlobals::Ngrid1_e[0 as ::core::ffi::c_int as usize]
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(i as isize))
                                .offset(k3 as isize))
                                .r;
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                (*(*(*(*CGlobals::VHart_Boundary
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(
                                    (CGlobals::Ngrid1_e[0 as ::core::ffi::c_int as usize]
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(i as isize))
                                .offset(k3 as isize))
                                .i;
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_15267: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_15271: {
                            (*(*(*VHart_Boundary_a.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(k3 as isize))
                            .r = (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            (*(*(*VHart_Boundary_a.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(k3 as isize))
                            .i = (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            k3 += 1 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_15083: {
        k3 = 0 as ::core::ffi::c_int;
        while k3 < CGlobals::Ngrid3 {
            'port_c_scope_15114: {
                'port_c_scope_15115: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_15188: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                (*(*(*(*CGlobals::VHart_Boundary
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                                .offset(k3 as isize))
                                .r;
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                (*(*(*(*CGlobals::VHart_Boundary
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                                .offset(k3 as isize))
                                .i;
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_15117: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid2 {
                        'port_c_scope_15121: {
                            (*(*(*VHart_Boundary_a.offset(1 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(k3 as isize))
                            .r = (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            (*(*(*VHart_Boundary_a.offset(1 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(k3 as isize))
                            .i = (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            k3 += 1 as ::core::ffi::c_int;
        }
    }
    fftw_destroy_plan(p);
    fftw_cleanup();
    fftw_free(r#in as *mut ::core::ffi::c_void);
    fftw_free(out as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Inverse_FFT1D_Poisson(
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut r#in: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut out: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut p: fftw_plan = ::core::ptr::null_mut::<fftw_plan_s>();
    r#in = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    out = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid3,
        r#in,
        out,
        1 as ::core::ffi::c_int,
        FFTW_ESTIMATE,
    );
    'port_c_scope_12883: {
        BN_AB = 0 as ::core::ffi::c_int;
        while BN_AB < CGlobals::My_NumGridB_AB {
            'port_c_scope_12934: {
                'port_c_scope_12935: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_13003: {
                            (*r#in.offset(i as isize))[0 as ::core::ffi::c_int as usize] =
                                *ReRhok.offset((BN_AB + i) as isize);
                            (*r#in.offset(i as isize))[1 as ::core::ffi::c_int as usize] =
                                *ImRhok.offset((BN_AB + i) as isize);
                        }
                        i += 1;
                    }
                }
                fftw_execute(p);
                'port_c_scope_12937: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid3 {
                        'port_c_scope_12941: {
                            *ReRhok.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[0 as ::core::ffi::c_int as usize];
                            *ImRhok.offset((BN_AB + i) as isize) =
                                (*out.offset(i as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        i += 1;
                    }
                }
            }
            BN_AB += CGlobals::Ngrid3;
        }
    }
    fftw_destroy_plan(p);
    fftw_cleanup();
    fftw_free(r#in as *mut ::core::ffi::c_void);
    fftw_free(out as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Get_Value_inReal1D(
    mut complex_flag: ::core::ffi::c_int,
    mut ReVr: *mut ::core::ffi::c_double,
    mut ImVr: *mut ::core::ffi::c_double,
    mut ReVk: *mut ::core::ffi::c_double,
    mut ImVk: *mut ::core::ffi::c_double,
) {
    let mut BN_AB: ::core::ffi::c_int = 0;
    Inverse_FFT1D_Poisson(ReVk, ImVk);
    if complex_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_12789: {
            'port_c_scope_12836: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_12840: {
                        *ReVr.offset(BN_AB as isize) = *ReVk.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
        }
    } else if complex_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_12792: {
            'port_c_scope_12793: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_12797: {
                        *ReVr.offset(BN_AB as isize) = *ReVk.offset(BN_AB as isize);
                        *ImVr.offset(BN_AB as isize) = *ImVk.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
        }
    }
}

pub const FFTW_ESTIMATE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int;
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
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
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
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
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
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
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
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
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
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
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
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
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
        pub(super) static mut W: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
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
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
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
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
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
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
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
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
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
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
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
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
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
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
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
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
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
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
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
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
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
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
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
        pub(super) static mut U: [::core::ffi::c_double; 30];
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
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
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
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a1_dftD: ::core::ffi::c_double;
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
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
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
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut atomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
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
#[repr(C)]
pub struct fftw_plan_s {
    _private: [u8; 0],
}
