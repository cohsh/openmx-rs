// Original source: source/Poisson_ESM.c.
// /**********************************************************************
//   Poisson_ESM.c:
//
//      Poisson_ESM.c is a subroutine to solve Poisson's equations
//      for effective screening medium (ESM) method calculations.
//
//   References for ESM method:
//
//      [1] M.Otani and O.Sugino, PRB 73, 115407 (2006).
//      [2] O.Sugino et al., Surf.Sci., 601, 5237 (2007).
//      [3] M.Otani et al., J.Phys.Soc.Jp., 77, 024802 (2008).
//      [4] T. Ohwaki et al., J. Chem. Phys., 136, 134101 (2012).
//
//   Log of Poisson_ESM.c:
//
//      01/10/2011  Released by T.Ohwaki and M.Otani
//      01/05/2012  Revised by T.Ohwaki (for new division structure)
//      04/06/2012  Revised by T.Ohwaki
//      01/31/2019  modified by AdvanceSoft
//      09/13/2019  modified by S.Hagiwara
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn Cross_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
        c: *mut ::core::ffi::c_double,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn fftw_plan_dft_1d(
        n: ::core::ffi::c_int,
        r#in: *mut fftw_complex,
        out: *mut fftw_complex,
        sign: ::core::ffi::c_int,
        flags: ::core::ffi::c_uint,
    ) -> fftw_plan;
    fn fftw_execute(p: fftw_plan);
    fn fftw_malloc(n: size_t) -> *mut ::core::ffi::c_void;
    fn fftw_free(p: *mut ::core::ffi::c_void);
    fn fftw_cleanup();
    fn fftw_destroy_plan(p: fftw_plan);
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

#[no_mangle]
pub unsafe extern "C" fn Poisson_ESM(
    mut fft_charge_flag: ::core::ffi::c_int,
    mut ReRhok: *mut ::core::ffi::c_double,
    mut ImRhok: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut kz1: ::core::ffi::c_int = 0;
    let mut BN_CB: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut GNs: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GridArea: ::core::ffi::c_double = 0.;
    let mut tmpv: [::core::ffi::c_double; 4] = [0.; 4];
    let mut sk1: ::core::ffi::c_double = 0.;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut G2: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Gz2: ::core::ffi::c_double = 0.;
    let mut Gp: ::core::ffi::c_double = 0.;
    let mut Gp2: ::core::ffi::c_double = 0.;
    let mut z0: ::core::ffi::c_double = 0.;
    let mut z1: ::core::ffi::c_double = 0.;
    let mut zz: ::core::ffi::c_double = 0.;
    let mut ReRhok_tmp: ::core::ffi::c_double = 0.;
    let mut ImRhok_tmp: ::core::ffi::c_double = 0.;
    let mut sin_tmp: ::core::ffi::c_double = 0.;
    let mut cos_tmp: ::core::ffi::c_double = 0.;
    let mut exp_tmp1: ::core::ffi::c_double = 0.;
    let mut exp_tmp2: ::core::ffi::c_double = 0.;
    let mut exp_tmp3: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut tmp5: ::core::ffi::c_double = 0.;
    let mut tmp6: ::core::ffi::c_double = 0.;
    let mut PI2: ::core::ffi::c_double = 0.;
    let mut PI4: ::core::ffi::c_double = 0.;
    let mut tmp1r: ::core::ffi::c_double = 0.;
    let mut tmp1i: ::core::ffi::c_double = 0.;
    let mut tmp2r: ::core::ffi::c_double = 0.;
    let mut tmp2i: ::core::ffi::c_double = 0.;
    let mut tmp3r: ::core::ffi::c_double = 0.;
    let mut tmp3i: ::core::ffi::c_double = 0.;
    let mut tmp4r: ::core::ffi::c_double = 0.;
    let mut tmp4i: ::core::ffi::c_double = 0.;
    let mut tmp5r: ::core::ffi::c_double = 0.;
    let mut tmp5i: ::core::ffi::c_double = 0.;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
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
    let mut in0: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut out0: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut p0: fftw_plan = ::core::ptr::null_mut::<fftw_plan_s>();
    let mut nz_l: ::core::ffi::c_int = 0;
    let mut nz_r: ::core::ffi::c_int = 0;
    let mut z_l: ::core::ffi::c_double = 0.;
    let mut z_r: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut f2: ::core::ffi::c_double = 0.;
    let mut f3: ::core::ffi::c_double = 0.;
    let mut f4: ::core::ffi::c_double = 0.;
    let mut a0: ::core::ffi::c_double = 0.;
    let mut a1: ::core::ffi::c_double = 0.;
    let mut a2: ::core::ffi::c_double = 0.;
    let mut a3: ::core::ffi::c_double = 0.;
    let mut esm_nfit: ::core::ffi::c_int = 0;
    esm_nfit = 4 as ::core::ffi::c_int;
    in0 = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    out0 = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    if myid == Host_ID {
        'port_c_scope_19166: {
            printf(
                b"<Poisson_ESM> Poisson's equation using FFT & ESM...\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if CGlobals::ESM_switch == 1 as ::core::ffi::c_int {
                printf(
                    b"<Poisson_ESM> Boundary condition = vacuum | cell | vacuum\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            if CGlobals::ESM_switch == 2 as ::core::ffi::c_int {
                printf(
                    b"<Poisson_ESM> Boundary condition = metal| | cell | metal \n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            if CGlobals::ESM_switch == 3 as ::core::ffi::c_int {
                printf(
                    b"<Poisson_ESM> Boundary condition = vacuum | cell | metal \n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            if CGlobals::ESM_switch == 4 as ::core::ffi::c_int {
                printf(
                    b"<Poisson_ESM> Boundary condition = uniform electric field \n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    Cross_Product(
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmpv as *mut ::core::ffi::c_double,
    );
    GridArea = sqrt(
        tmpv[1 as ::core::ffi::c_int as usize] * tmpv[1 as ::core::ffi::c_int as usize]
            + tmpv[2 as ::core::ffi::c_int as usize] * tmpv[2 as ::core::ffi::c_int as usize]
            + tmpv[3 as ::core::ffi::c_int as usize] * tmpv[3 as ::core::ffi::c_int as usize],
    ) * 0.529177249f64;
    PI2 = 2.0f64 * PI;
    PI4 = 4.0f64 * PI;
    if fft_charge_flag == 1 as ::core::ffi::c_int || fft_charge_flag == 2 as ::core::ffi::c_int {
        FFT_Density(0 as ::core::ffi::c_int, ReRhok, ImRhok);
    }
    if myid == Host_ID {
        'port_c_scope_19030: {
            printf(
                b"<Poisson_ESM> Total number of electrons = %12.9f \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                *ReRhok.offset(0 as ::core::ffi::c_int as isize) * CGlobals::GridVol,
            );
            fflush(CGlobals::stdout);
        }
    }
    tmp0 =
        1.0f64 / (CGlobals::Ngrid1 * CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
    N2D = CGlobals::Ngrid3 * CGlobals::Ngrid2;
    GNs = (myid * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * CGlobals::Ngrid1;
    z0 = CGlobals::tv[1 as ::core::ffi::c_int as usize][CGlobals::ESM_direction as usize] / 2.0f64;
    'port_c_scope_10225: {
        BN_CB = 0 as ::core::ffi::c_int;
        while BN_CB < CGlobals::My_NumGridB_CB {
            'port_c_scope_18812: {
                'port_c_scope_18813: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_18817: {
                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                sk1 = k1 as ::core::ffi::c_double;
                            } else {
                                sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                            }
                            Gz = sk1
                                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                    [CGlobals::ESM_direction as usize];
                            ReRhok_tmp = *ReRhok.offset((BN_CB + k1) as isize);
                            ImRhok_tmp = *ImRhok.offset((BN_CB + k1) as isize);
                            sin_tmp = sin(Gz * z0);
                            cos_tmp = cos(Gz * z0);
                            tmp1r = ReRhok_tmp * cos_tmp + ImRhok_tmp * sin_tmp;
                            tmp1i = ImRhok_tmp * cos_tmp - ReRhok_tmp * sin_tmp;
                            *ReRhok.offset((BN_CB + k1) as isize) = tmp1r;
                            *ImRhok.offset((BN_CB + k1) as isize) = tmp1i;
                        }
                        k1 += 1;
                    }
                }
            }
            BN_CB += CGlobals::Ngrid1;
        }
    }
    if CGlobals::ESM_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_10696: {
            p0 = fftw_plan_dft_1d(
                CGlobals::Ngrid1,
                in0,
                out0,
                1 as ::core::ffi::c_int,
                FFTW_ESTIMATE,
            );
            'port_c_scope_16364: {
                BN_CB = 0 as ::core::ffi::c_int;
                while BN_CB < CGlobals::My_NumGridB_CB {
                    'port_c_scope_18005: {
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
                                [CGlobals::iESM[2 as ::core::ffi::c_int as usize] as usize]
                            + sk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [CGlobals::iESM[2 as ::core::ffi::c_int as usize] as usize];
                        Gy = sk2
                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [CGlobals::iESM[3 as ::core::ffi::c_int as usize] as usize]
                            + sk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [CGlobals::iESM[3 as ::core::ffi::c_int as usize] as usize];
                        Gp2 = Gx * Gx + Gy * Gy;
                        Gp = sqrt(Gp2);
                        if k2 != 0 as ::core::ffi::c_int || k3 != 0 as ::core::ffi::c_int {
                            'port_c_scope_18017: {
                                tmp1r = 0.0f64;
                                tmp1i = 0.0f64;
                                tmp2r = 0.0f64;
                                tmp2i = 0.0f64;
                                'port_c_scope_18022: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_18277: {
                                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                                sk1 = k1 as ::core::ffi::c_double;
                                            } else {
                                                sk1 = (k1 - CGlobals::Ngrid1)
                                                    as ::core::ffi::c_double;
                                            }
                                            Gz = sk1
                                                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                                    [CGlobals::ESM_direction as usize];
                                            Gz2 = Gz * Gz;
                                            G2 = Gp2 + Gz2;
                                            ReRhok_tmp = *ReRhok.offset((BN_CB + k1) as isize);
                                            ImRhok_tmp = *ImRhok.offset((BN_CB + k1) as isize);
                                            sin_tmp = sin(Gz * z0);
                                            cos_tmp = cos(Gz * z0);
                                            tmp1r += (ReRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                - ImRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * tmp0;
                                            tmp1i += (ImRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                + ReRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * tmp0;
                                            tmp2r += (ReRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                + ImRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * tmp0;
                                            tmp2i += (ImRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                - ReRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * tmp0;
                                            *ReRhok.offset((BN_CB + k1) as isize) =
                                                PI4 * ReRhok_tmp / G2 * tmp0;
                                            *ImRhok.offset((BN_CB + k1) as isize) =
                                                PI4 * ImRhok_tmp / G2 * tmp0;
                                        }
                                        k1 += 1;
                                    }
                                }
                                'port_c_scope_18023: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_18227: {
                                            (*in0.offset(k1 as isize))
                                                [0 as ::core::ffi::c_int as usize] =
                                                *ReRhok.offset((BN_CB + k1) as isize);
                                            (*in0.offset(k1 as isize))
                                                [1 as ::core::ffi::c_int as usize] =
                                                *ImRhok.offset((BN_CB + k1) as isize);
                                        }
                                        k1 += 1;
                                    }
                                }
                                fftw_execute(p0);
                                'port_c_scope_18025: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_18172: {
                                            *ReRhok.offset((BN_CB + k1) as isize) = (*out0
                                                .offset(k1 as isize))
                                                [0 as ::core::ffi::c_int as usize];
                                            *ImRhok.offset((BN_CB + k1) as isize) = (*out0
                                                .offset(k1 as isize))
                                                [1 as ::core::ffi::c_int as usize];
                                        }
                                        k1 += 1;
                                    }
                                }
                                'port_c_scope_18026: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_18030: {
                                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                                sk1 = k1 as ::core::ffi::c_double;
                                            } else {
                                                sk1 = (k1 - CGlobals::Ngrid1)
                                                    as ::core::ffi::c_double;
                                            }
                                            zz = sk1
                                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                    [CGlobals::ESM_direction as usize]
                                                / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                            exp_tmp1 = -PI2 * exp(Gp * (zz - z0)) / Gp;
                                            exp_tmp2 = -PI2 * exp(-Gp * (zz + z0)) / Gp;
                                            *ReRhok.offset((BN_CB + k1) as isize) +=
                                                exp_tmp1 * tmp1r + exp_tmp2 * tmp2r;
                                            *ImRhok.offset((BN_CB + k1) as isize) +=
                                                exp_tmp1 * tmp1i + exp_tmp2 * tmp2i;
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
            if myid == Host_ID {
                'port_c_scope_16367: {
                    tmp5r = *ReRhok.offset(0 as ::core::ffi::c_int as isize);
                    tmp5i = *ImRhok.offset(0 as ::core::ffi::c_int as isize);
                    *ReRhok.offset(0 as ::core::ffi::c_int as isize) =
                        -PI2 * (z0 * z0) * *ReRhok.offset(0 as ::core::ffi::c_int as isize) * tmp0;
                    *ImRhok.offset(0 as ::core::ffi::c_int as isize) =
                        -PI2 * (z0 * z0) * *ImRhok.offset(0 as ::core::ffi::c_int as isize) * tmp0;
                    tmp1r = 0.0f64;
                    tmp1i = 0.0f64;
                    tmp2r = 0.0f64;
                    tmp2i = 0.0f64;
                    tmp3r = 0.0f64;
                    tmp3i = 0.0f64;
                    'port_c_scope_16378: {
                        k1 = 1 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_17673: {
                                if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                    sk1 = k1 as ::core::ffi::c_double;
                                } else {
                                    sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                                }
                                Gz = sk1
                                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize];
                                Gz2 = Gz * Gz;
                                ReRhok_tmp = *ReRhok.offset(k1 as isize);
                                ImRhok_tmp = *ImRhok.offset(k1 as isize);
                                sin_tmp = sin(Gz * z0);
                                cos_tmp = cos(Gz * z0);
                                tmp1r += (-ReRhok_tmp * sin_tmp - ImRhok_tmp * cos_tmp) / Gz * tmp0;
                                tmp1i += (-ImRhok_tmp * sin_tmp + ReRhok_tmp * cos_tmp) / Gz * tmp0;
                                tmp2r += (ReRhok_tmp * sin_tmp - ImRhok_tmp * cos_tmp) / Gz * tmp0;
                                tmp2i += (ImRhok_tmp * sin_tmp + ReRhok_tmp * cos_tmp) / Gz * tmp0;
                                tmp3r += ReRhok_tmp * cos_tmp / Gz2 * tmp0;
                                tmp3i += ImRhok_tmp * cos_tmp / Gz2 * tmp0;
                                *ReRhok.offset(k1 as isize) = PI4 * ReRhok_tmp / Gz2 * tmp0;
                                *ImRhok.offset(k1 as isize) = PI4 * ImRhok_tmp / Gz2 * tmp0;
                            }
                            k1 += 1;
                        }
                    }
                    'port_c_scope_16379: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_17629: {
                                (*in0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize] =
                                    *ReRhok.offset(k1 as isize);
                                (*in0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize] =
                                    *ImRhok.offset(k1 as isize);
                            }
                            k1 += 1;
                        }
                    }
                    fftw_execute(p0);
                    'port_c_scope_16381: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_17580: {
                                *ReRhok.offset(k1 as isize) =
                                    (*out0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize];
                                *ImRhok.offset(k1 as isize) =
                                    (*out0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize];
                            }
                            k1 += 1;
                        }
                    }
                    'port_c_scope_16382: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_17415: {
                                if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                    sk1 = k1 as ::core::ffi::c_double;
                                } else {
                                    sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                                }
                                zz = sk1
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ReRhok.offset(k1 as isize) += -PI2 * (zz * zz) * tmp5r * tmp0
                                    - PI2 * (zz - z0) * tmp1r
                                    - PI2 * (zz + z0) * tmp2r
                                    - PI4 * tmp3r;
                                *ImRhok.offset(k1 as isize) += -PI2 * (zz * zz) * tmp5i * tmp0
                                    - PI2 * (zz - z0) * tmp1i
                                    - PI2 * (zz + z0) * tmp2i
                                    - PI4 * tmp3i;
                            }
                            k1 += 1;
                        }
                    }
                    nz_l = CGlobals::Ngrid1 / 2 as ::core::ffi::c_int + esm_nfit;
                    nz_r = CGlobals::Ngrid1 / 2 as ::core::ffi::c_int - esm_nfit;
                    z_l = CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize]
                        / CGlobals::Ngrid1 as ::core::ffi::c_double
                        * (nz_l - CGlobals::Ngrid1) as ::core::ffi::c_double;
                    z_r = CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize]
                        / CGlobals::Ngrid1 as ::core::ffi::c_double
                        * nz_r as ::core::ffi::c_double;
                    f1 = *ReRhok.offset(nz_r as isize);
                    f2 = *ReRhok.offset(nz_l as isize);
                    f3 = -PI4 * z_r * tmp5r * tmp0 - PI2 * tmp1r - PI2 * tmp2r;
                    f4 = -PI4 * z_l * tmp5r * tmp0 - PI2 * tmp1r - PI2 * tmp2r;
                    z_l += CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    a0 = (f1 * z_l * z_l * (z_l - 3.0f64 * z_r)
                        + z_r
                            * (f3 * z_l * z_l * (-z_l + z_r)
                                + z_r * (f2 * (3.0f64 * z_l - z_r) + f4 * z_l * (-z_l + z_r))))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a1 = (f3 * z_l * z_l * z_l
                        + z_l * (6.0f64 * f1 - 6.0f64 * f2 + (f3 + 2.0f64 * f4) * z_l) * z_r
                        - (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 + f4)
                            * z_l
                            * z_r
                            * z_r
                        - f4 * z_r * z_r * z_r)
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a2 = (-(3 as ::core::ffi::c_int) as ::core::ffi::c_double * f1 * (z_l + z_r)
                        + 3.0f64 * f2 * (z_l + z_r)
                        - (z_l - z_r)
                            * (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 * z_l
                                + f4 * z_l
                                + f3 * z_r
                                + 2 as ::core::ffi::c_int as ::core::ffi::c_double * f4 * z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a3 = (2.0f64 * f1 - 2.0f64 * f2 + (f3 + f4) * (z_l - z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    'port_c_scope_16396: {
                        k1 = nz_r;
                        while k1 <= nz_l {
                            'port_c_scope_16888: {
                                zz = k1 as ::core::ffi::c_double
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ReRhok.offset(k1 as isize) = a0 + (a1 + (a2 + a3 * zz) * zz) * zz;
                            }
                            k1 += 1;
                        }
                    }
                    z_l -= CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    f1 = *ImRhok.offset(nz_r as isize);
                    f2 = *ImRhok.offset(nz_l as isize);
                    f3 = -PI4 * z_r * tmp5i * tmp0 - PI2 * tmp1i - PI2 * tmp2i;
                    f4 = -PI4 * z_l * tmp5i * tmp0 - PI2 * tmp1i - PI2 * tmp2i;
                    z_l += CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    a0 = (f1 * z_l * z_l * (z_l - 3.0f64 * z_r)
                        + z_r
                            * (f3 * z_l * z_l * (-z_l + z_r)
                                + z_r * (f2 * (3.0f64 * z_l - z_r) + f4 * z_l * (-z_l + z_r))))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a1 = (f3 * z_l * z_l * z_l
                        + z_l * (6.0f64 * f1 - 6.0f64 * f2 + (f3 + 2.0f64 * f4) * z_l) * z_r
                        - (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 + f4)
                            * z_l
                            * z_r
                            * z_r
                        - f4 * z_r * z_r * z_r)
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a2 = (-(3 as ::core::ffi::c_int) as ::core::ffi::c_double * f1 * (z_l + z_r)
                        + 3.0f64 * f2 * (z_l + z_r)
                        - (z_l - z_r)
                            * (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 * z_l
                                + f4 * z_l
                                + f3 * z_r
                                + 2 as ::core::ffi::c_int as ::core::ffi::c_double * f4 * z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a3 = (2.0f64 * f1 - 2.0f64 * f2 + (f3 + f4) * (z_l - z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    'port_c_scope_16407: {
                        k1 = nz_r;
                        while k1 <= nz_l {
                            'port_c_scope_16411: {
                                zz = k1 as ::core::ffi::c_double
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ImRhok.offset(k1 as isize) = a0 + (a1 + (a2 + a3 * zz) * zz) * zz;
                            }
                            k1 += 1;
                        }
                    }
                }
            }
        }
    } else if CGlobals::ESM_switch == 2 as ::core::ffi::c_int
        || CGlobals::ESM_switch == 4 as ::core::ffi::c_int
    {
        'port_c_scope_10699: {
            z1 = z0;
            p0 = fftw_plan_dft_1d(
                CGlobals::Ngrid1,
                in0,
                out0,
                1 as ::core::ffi::c_int,
                FFTW_ESTIMATE,
            );
            'port_c_scope_13404: {
                BN_CB = 0 as ::core::ffi::c_int;
                while BN_CB < CGlobals::My_NumGridB_CB {
                    'port_c_scope_15286: {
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
                                [CGlobals::iESM[2 as ::core::ffi::c_int as usize] as usize]
                            + sk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [CGlobals::iESM[2 as ::core::ffi::c_int as usize] as usize];
                        Gy = sk2
                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [CGlobals::iESM[3 as ::core::ffi::c_int as usize] as usize]
                            + sk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [CGlobals::iESM[3 as ::core::ffi::c_int as usize] as usize];
                        Gp2 = Gx * Gx + Gy * Gy;
                        Gp = sqrt(Gp2);
                        if k2 != 0 as ::core::ffi::c_int || k3 != 0 as ::core::ffi::c_int {
                            'port_c_scope_15298: {
                                tmp1r = 0.0f64;
                                tmp1i = 0.0f64;
                                tmp2r = 0.0f64;
                                tmp2i = 0.0f64;
                                tmp3r = 0.0f64;
                                tmp3i = 0.0f64;
                                tmp4r = 0.0f64;
                                tmp4i = 0.0f64;
                                'port_c_scope_15307: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_15628: {
                                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                                sk1 = k1 as ::core::ffi::c_double;
                                            } else {
                                                sk1 = (k1 - CGlobals::Ngrid1)
                                                    as ::core::ffi::c_double;
                                            }
                                            Gz = sk1
                                                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                                    [CGlobals::ESM_direction as usize];
                                            Gz2 = Gz * Gz;
                                            G2 = Gp2 + Gz2;
                                            ReRhok_tmp = *ReRhok.offset((BN_CB + k1) as isize);
                                            ImRhok_tmp = *ImRhok.offset((BN_CB + k1) as isize);
                                            sin_tmp = sin(Gz * z0);
                                            cos_tmp = cos(Gz * z0);
                                            exp_tmp1 = G2 * exp(Gp * (z1 - z0)) / tmp0;
                                            exp_tmp2 = G2 * exp(Gp * (z0 - z1)) / tmp0;
                                            tmp1r += (ReRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                - ImRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / exp_tmp1;
                                            tmp1i += (ImRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                + ReRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / exp_tmp1;
                                            tmp2r += (ReRhok_tmp * (Gp * cos_tmp + Gz * sin_tmp)
                                                - ImRhok_tmp * (Gp * sin_tmp - Gz * cos_tmp))
                                                / exp_tmp2;
                                            tmp2i += (ImRhok_tmp * (Gp * cos_tmp + Gz * sin_tmp)
                                                + ReRhok_tmp * (Gp * sin_tmp - Gz * cos_tmp))
                                                / exp_tmp2;
                                            tmp3r += (ReRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                + ImRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / exp_tmp1;
                                            tmp3i += (ImRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                - ReRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / exp_tmp1;
                                            tmp4r += (ReRhok_tmp * (Gp * cos_tmp + Gz * sin_tmp)
                                                + ImRhok_tmp * (Gp * sin_tmp - Gz * cos_tmp))
                                                / exp_tmp2;
                                            tmp4i += (ImRhok_tmp * (Gp * cos_tmp + Gz * sin_tmp)
                                                - ReRhok_tmp * (Gp * sin_tmp - Gz * cos_tmp))
                                                / exp_tmp2;
                                            *ReRhok.offset((BN_CB + k1) as isize) =
                                                PI4 * ReRhok_tmp / G2 * tmp0;
                                            *ImRhok.offset((BN_CB + k1) as isize) =
                                                PI4 * ImRhok_tmp / G2 * tmp0;
                                        }
                                        k1 += 1;
                                    }
                                }
                                'port_c_scope_15308: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_15578: {
                                            (*in0.offset(k1 as isize))
                                                [0 as ::core::ffi::c_int as usize] =
                                                *ReRhok.offset((BN_CB + k1) as isize);
                                            (*in0.offset(k1 as isize))
                                                [1 as ::core::ffi::c_int as usize] =
                                                *ImRhok.offset((BN_CB + k1) as isize);
                                        }
                                        k1 += 1;
                                    }
                                }
                                fftw_execute(p0);
                                'port_c_scope_15310: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_15523: {
                                            *ReRhok.offset((BN_CB + k1) as isize) = (*out0
                                                .offset(k1 as isize))
                                                [0 as ::core::ffi::c_int as usize];
                                            *ImRhok.offset((BN_CB + k1) as isize) = (*out0
                                                .offset(k1 as isize))
                                                [1 as ::core::ffi::c_int as usize];
                                        }
                                        k1 += 1;
                                    }
                                }
                                'port_c_scope_15311: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_15315: {
                                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                                sk1 = k1 as ::core::ffi::c_double;
                                            } else {
                                                sk1 = (k1 - CGlobals::Ngrid1)
                                                    as ::core::ffi::c_double;
                                            }
                                            zz = sk1
                                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                    [CGlobals::ESM_direction as usize]
                                                / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                            exp_tmp1 =
                                                -PI4 / Gp / (1.0f64 - exp(-4.0f64 * Gp * z1));
                                            exp_tmp2 =
                                                exp(Gp * (zz - z1)) - exp(-Gp * (zz + 3.0f64 * z1));
                                            exp_tmp3 =
                                                exp(Gp * (zz - 3.0f64 * z1)) - exp(-Gp * (zz + z1));
                                            *ReRhok.offset((BN_CB + k1) as isize) += exp_tmp1
                                                * (exp_tmp2 * (tmp1r + tmp2r)
                                                    + exp_tmp3 * (tmp3r + tmp4r));
                                            *ImRhok.offset((BN_CB + k1) as isize) += exp_tmp1
                                                * (exp_tmp2 * (tmp1i + tmp2i)
                                                    + exp_tmp3 * (tmp3i + tmp4i));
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
            if myid == Host_ID {
                'port_c_scope_13407: {
                    tmp5r = *ReRhok.offset(0 as ::core::ffi::c_int as isize);
                    tmp5i = *ImRhok.offset(0 as ::core::ffi::c_int as isize);
                    *ReRhok.offset(0 as ::core::ffi::c_int as isize) = -PI2
                        * (z0 * z0 - 2.0f64 * z0 * z1)
                        * *ReRhok.offset(0 as ::core::ffi::c_int as isize)
                        * tmp0;
                    *ImRhok.offset(0 as ::core::ffi::c_int as isize) = -PI2
                        * (z0 * z0 - 2.0f64 * z0 * z1)
                        * *ImRhok.offset(0 as ::core::ffi::c_int as isize)
                        * tmp0;
                    tmp1r = 0.0f64;
                    tmp1i = 0.0f64;
                    tmp2r = 0.0f64;
                    tmp2i = 0.0f64;
                    tmp3r = 0.0f64;
                    tmp3i = 0.0f64;
                    tmp4r = 0.0f64;
                    tmp4i = 0.0f64;
                    'port_c_scope_13420: {
                        k1 = 1 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_14901: {
                                if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                    sk1 = k1 as ::core::ffi::c_double;
                                } else {
                                    sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                                }
                                Gz = sk1
                                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize];
                                Gz2 = Gz * Gz;
                                ReRhok_tmp = *ReRhok.offset(k1 as isize);
                                ImRhok_tmp = *ImRhok.offset(k1 as isize);
                                sin_tmp = sin(Gz * z0);
                                cos_tmp = cos(Gz * z0);
                                tmp1r += (ReRhok_tmp * cos_tmp - ImRhok_tmp * sin_tmp) / Gz2 * tmp0;
                                tmp1i += (ImRhok_tmp * cos_tmp + ReRhok_tmp * sin_tmp) / Gz2 * tmp0;
                                tmp2r += (ReRhok_tmp * cos_tmp + ImRhok_tmp * sin_tmp) / Gz2 * tmp0;
                                tmp2i += (ImRhok_tmp * cos_tmp - ReRhok_tmp * sin_tmp) / Gz2 * tmp0;
                                tmp3r += ReRhok_tmp * sin_tmp / Gz * tmp0;
                                tmp3i += ImRhok_tmp * sin_tmp / Gz * tmp0;
                                tmp4r += -ImRhok_tmp * cos_tmp / Gz * tmp0;
                                tmp4i += ReRhok_tmp * cos_tmp / Gz * tmp0;
                                *ReRhok.offset(k1 as isize) = PI4 * ReRhok_tmp / Gz2 * tmp0;
                                *ImRhok.offset(k1 as isize) = PI4 * ImRhok_tmp / Gz2 * tmp0;
                            }
                            k1 += 1;
                        }
                    }
                    'port_c_scope_13421: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_14857: {
                                (*in0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize] =
                                    *ReRhok.offset(k1 as isize);
                                (*in0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize] =
                                    *ImRhok.offset(k1 as isize);
                            }
                            k1 += 1;
                        }
                    }
                    fftw_execute(p0);
                    'port_c_scope_13423: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_14808: {
                                *ReRhok.offset(k1 as isize) =
                                    (*out0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize];
                                *ImRhok.offset(k1 as isize) =
                                    (*out0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize];
                            }
                            k1 += 1;
                        }
                    }
                    'port_c_scope_13424: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_14564: {
                                if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                    sk1 = k1 as ::core::ffi::c_double;
                                } else {
                                    sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                                }
                                zz = sk1
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ReRhok.offset(k1 as isize) += -PI2 * (zz * zz) * tmp5r * tmp0
                                    - PI2 * (zz + z1) / z1 * tmp1r
                                    + PI2 * (zz - z1) / z1 * tmp2r
                                    + PI4 * (z1 - z0) * tmp3r
                                    - PI4 * (z1 - z0) * tmp4r * zz / z1
                                    - 0.5f64 * CGlobals::V_ESM * (zz - z1) / z1;
                                *ImRhok.offset(k1 as isize) += -PI2 * (zz * zz) * tmp5i * tmp0
                                    - PI2 * (zz + z1) / z1 * tmp1i
                                    + PI2 * (zz - z1) / z1 * tmp2i
                                    + PI4 * (z1 - z0) * tmp3i
                                    - PI4 * (z1 - z0) * tmp4i * zz / z1;
                            }
                            k1 += 1;
                        }
                    }
                    nz_l = CGlobals::Ngrid1 / 2 as ::core::ffi::c_int + esm_nfit;
                    nz_r = CGlobals::Ngrid1 / 2 as ::core::ffi::c_int - esm_nfit;
                    z_l = CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize]
                        / CGlobals::Ngrid1 as ::core::ffi::c_double
                        * (nz_l - CGlobals::Ngrid1) as ::core::ffi::c_double;
                    z_r = CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize]
                        / CGlobals::Ngrid1 as ::core::ffi::c_double
                        * nz_r as ::core::ffi::c_double;
                    f1 = *ReRhok.offset(nz_r as isize);
                    f2 = *ReRhok.offset(nz_l as isize);
                    f3 = -PI4 * z_r * tmp5r * tmp0 - PI2 / z1 * tmp1r + PI2 / z1 * tmp2r
                        - PI4 * (z1 - z0) * tmp4r / z1
                        - 0.5f64 * CGlobals::V_ESM / z1;
                    f4 = -PI4 * z_l * tmp5r * tmp0 - PI2 / z1 * tmp1r + PI2 / z1 * tmp2r
                        - PI4 * (z1 - z0) * tmp4r / z1
                        - 0.5f64 * CGlobals::V_ESM / z1;
                    z_l += CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    a0 = (f1 * z_l * z_l * (z_l - 3.0f64 * z_r)
                        + z_r
                            * (f3 * z_l * z_l * (-z_l + z_r)
                                + z_r * (f2 * (3.0f64 * z_l - z_r) + f4 * z_l * (-z_l + z_r))))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a1 = (f3 * z_l * z_l * z_l
                        + z_l * (6.0f64 * f1 - 6.0f64 * f2 + (f3 + 2.0f64 * f4) * z_l) * z_r
                        - (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 + f4)
                            * z_l
                            * z_r
                            * z_r
                        - f4 * z_r * z_r * z_r)
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a2 = (-(3 as ::core::ffi::c_int) as ::core::ffi::c_double * f1 * (z_l + z_r)
                        + 3.0f64 * f2 * (z_l + z_r)
                        - (z_l - z_r)
                            * (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 * z_l
                                + f4 * z_l
                                + f3 * z_r
                                + 2 as ::core::ffi::c_int as ::core::ffi::c_double * f4 * z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a3 = (2.0f64 * f1 - 2.0f64 * f2 + (f3 + f4) * (z_l - z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    'port_c_scope_13438: {
                        k1 = nz_r;
                        while k1 <= nz_l {
                            'port_c_scope_13975: {
                                zz = k1 as ::core::ffi::c_double
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ReRhok.offset(k1 as isize) = a0 + (a1 + (a2 + a3 * zz) * zz) * zz;
                            }
                            k1 += 1;
                        }
                    }
                    z_l -= CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    f1 = *ImRhok.offset(nz_r as isize);
                    f2 = *ImRhok.offset(nz_l as isize);
                    f3 = -PI4 * z_r * tmp5i * tmp0 - PI2 / z1 * tmp1i + PI2 / z1 * tmp2i
                        - PI4 * (z1 - z0) * tmp4i / z1;
                    f4 = -PI4 * z_l * tmp5i * tmp0 - PI2 / z1 * tmp1i + PI2 / z1 * tmp2i
                        - PI4 * (z1 - z0) * tmp4i / z1;
                    z_l += CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    a0 = (f1 * z_l * z_l * (z_l - 3.0f64 * z_r)
                        + z_r
                            * (f3 * z_l * z_l * (-z_l + z_r)
                                + z_r * (f2 * (3.0f64 * z_l - z_r) + f4 * z_l * (-z_l + z_r))))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a1 = (f3 * z_l * z_l * z_l
                        + z_l * (6.0f64 * f1 - 6.0f64 * f2 + (f3 + 2.0f64 * f4) * z_l) * z_r
                        - (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 + f4)
                            * z_l
                            * z_r
                            * z_r
                        - f4 * z_r * z_r * z_r)
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a2 = (-(3 as ::core::ffi::c_int) as ::core::ffi::c_double * f1 * (z_l + z_r)
                        + 3.0f64 * f2 * (z_l + z_r)
                        - (z_l - z_r)
                            * (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 * z_l
                                + f4 * z_l
                                + f3 * z_r
                                + 2 as ::core::ffi::c_int as ::core::ffi::c_double * f4 * z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a3 = (2.0f64 * f1 - 2.0f64 * f2 + (f3 + f4) * (z_l - z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    'port_c_scope_13449: {
                        k1 = nz_r;
                        while k1 <= nz_l {
                            'port_c_scope_13453: {
                                zz = k1 as ::core::ffi::c_double
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ImRhok.offset(k1 as isize) = a0 + (a1 + (a2 + a3 * zz) * zz) * zz;
                            }
                            k1 += 1;
                        }
                    }
                }
            }
        }
    } else if CGlobals::ESM_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10702: {
            z1 = z0;
            p0 = fftw_plan_dft_1d(
                CGlobals::Ngrid1,
                in0,
                out0,
                1 as ::core::ffi::c_int,
                FFTW_ESTIMATE,
            );
            'port_c_scope_10705: {
                BN_CB = 0 as ::core::ffi::c_int;
                while BN_CB < CGlobals::My_NumGridB_CB {
                    'port_c_scope_12411: {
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
                                [CGlobals::iESM[2 as ::core::ffi::c_int as usize] as usize]
                            + sk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [CGlobals::iESM[2 as ::core::ffi::c_int as usize] as usize];
                        Gy = sk2
                            * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [CGlobals::iESM[3 as ::core::ffi::c_int as usize] as usize]
                            + sk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [CGlobals::iESM[3 as ::core::ffi::c_int as usize] as usize];
                        Gp2 = Gx * Gx + Gy * Gy;
                        Gp = sqrt(Gp2);
                        if k2 != 0 as ::core::ffi::c_int || k3 != 0 as ::core::ffi::c_int {
                            'port_c_scope_12423: {
                                tmp1r = 0.0f64;
                                tmp1i = 0.0f64;
                                tmp2r = 0.0f64;
                                tmp2i = 0.0f64;
                                tmp3r = 0.0f64;
                                tmp3i = 0.0f64;
                                'port_c_scope_12430: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_12714: {
                                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                                sk1 = k1 as ::core::ffi::c_double;
                                            } else {
                                                sk1 = (k1 - CGlobals::Ngrid1)
                                                    as ::core::ffi::c_double;
                                            }
                                            Gz = sk1
                                                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                                    [CGlobals::ESM_direction as usize];
                                            Gz2 = Gz * Gz;
                                            G2 = Gp2 + Gz2;
                                            ReRhok_tmp = *ReRhok.offset((BN_CB + k1) as isize);
                                            ImRhok_tmp = *ImRhok.offset((BN_CB + k1) as isize);
                                            sin_tmp = sin(Gz * z0);
                                            cos_tmp = cos(Gz * z0);
                                            tmp1r += (ReRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                - ImRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * exp(Gp * (z1 - z0))
                                                * tmp0;
                                            tmp1i += (ImRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                + ReRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * exp(Gp * (z1 - z0))
                                                * tmp0;
                                            tmp2r += (ReRhok_tmp * (Gp * cos_tmp + Gz * sin_tmp)
                                                - ImRhok_tmp * (Gp * sin_tmp - Gz * cos_tmp))
                                                / G2
                                                * exp(Gp * (z0 - z1))
                                                * tmp0;
                                            tmp2i += (ImRhok_tmp * (Gp * cos_tmp + Gz * sin_tmp)
                                                + ReRhok_tmp * (Gp * sin_tmp - Gz * cos_tmp))
                                                / G2
                                                * exp(Gp * (z0 - z1))
                                                * tmp0;
                                            tmp3r += (ReRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                + ImRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * tmp0;
                                            tmp3i += (ImRhok_tmp * (Gp * cos_tmp - Gz * sin_tmp)
                                                - ReRhok_tmp * (Gp * sin_tmp + Gz * cos_tmp))
                                                / G2
                                                * tmp0;
                                            *ReRhok.offset((BN_CB + k1) as isize) =
                                                PI4 * ReRhok_tmp / G2 * tmp0;
                                            *ImRhok.offset((BN_CB + k1) as isize) =
                                                PI4 * ImRhok_tmp / G2 * tmp0;
                                        }
                                        k1 += 1;
                                    }
                                }
                                'port_c_scope_12431: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_12664: {
                                            (*in0.offset(k1 as isize))
                                                [0 as ::core::ffi::c_int as usize] =
                                                *ReRhok.offset((BN_CB + k1) as isize);
                                            (*in0.offset(k1 as isize))
                                                [1 as ::core::ffi::c_int as usize] =
                                                *ImRhok.offset((BN_CB + k1) as isize);
                                        }
                                        k1 += 1;
                                    }
                                }
                                fftw_execute(p0);
                                'port_c_scope_12433: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_12609: {
                                            *ReRhok.offset((BN_CB + k1) as isize) = (*out0
                                                .offset(k1 as isize))
                                                [0 as ::core::ffi::c_int as usize];
                                            *ImRhok.offset((BN_CB + k1) as isize) = (*out0
                                                .offset(k1 as isize))
                                                [1 as ::core::ffi::c_int as usize];
                                        }
                                        k1 += 1;
                                    }
                                }
                                'port_c_scope_12434: {
                                    k1 = 0 as ::core::ffi::c_int;
                                    while k1 < CGlobals::Ngrid1 {
                                        'port_c_scope_12438: {
                                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                                sk1 = k1 as ::core::ffi::c_double;
                                            } else {
                                                sk1 = (k1 - CGlobals::Ngrid1)
                                                    as ::core::ffi::c_double;
                                            }
                                            zz = sk1
                                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                    [CGlobals::ESM_direction as usize]
                                                / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                            exp_tmp1 = -PI2 * exp(Gp * (zz - z1)) / Gp;
                                            exp_tmp2 = PI2
                                                * (exp(Gp * (zz - z0 - 2.0f64 * z1))
                                                    - exp(-Gp * (zz + z0)))
                                                / Gp;
                                            *ReRhok.offset((BN_CB + k1) as isize) +=
                                                exp_tmp1 * (tmp1r + tmp2r) + exp_tmp2 * tmp3r;
                                            *ImRhok.offset((BN_CB + k1) as isize) +=
                                                exp_tmp1 * (tmp1i + tmp2i) + exp_tmp2 * tmp3i;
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
            if myid == Host_ID {
                'port_c_scope_10708: {
                    tmp5r = *ReRhok.offset(0 as ::core::ffi::c_int as isize);
                    tmp5i = *ImRhok.offset(0 as ::core::ffi::c_int as isize);
                    *ReRhok.offset(0 as ::core::ffi::c_int as isize) = -PI2
                        * (z0 * z0 - 4.0f64 * z0 * z1)
                        * *ReRhok.offset(0 as ::core::ffi::c_int as isize)
                        * tmp0;
                    *ImRhok.offset(0 as ::core::ffi::c_int as isize) = -PI2
                        * (z0 * z0 - 4.0f64 * z0 * z1)
                        * *ImRhok.offset(0 as ::core::ffi::c_int as isize)
                        * tmp0;
                    tmp1r = 0.0f64;
                    tmp1i = 0.0f64;
                    tmp2r = 0.0f64;
                    tmp2i = 0.0f64;
                    tmp3r = 0.0f64;
                    tmp3i = 0.0f64;
                    'port_c_scope_10719: {
                        k1 = 1 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_12046: {
                                if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                    sk1 = k1 as ::core::ffi::c_double;
                                } else {
                                    sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                                }
                                Gz = sk1
                                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize];
                                Gz2 = Gz * Gz;
                                ReRhok_tmp = *ReRhok.offset(k1 as isize);
                                ImRhok_tmp = *ImRhok.offset(k1 as isize);
                                sin_tmp = sin(Gz * z0);
                                cos_tmp = cos(Gz * z0);
                                tmp1r += (ReRhok_tmp * cos_tmp - ImRhok_tmp * sin_tmp) / Gz2 * tmp0;
                                tmp1i += (ImRhok_tmp * cos_tmp + ReRhok_tmp * sin_tmp) / Gz2 * tmp0;
                                tmp2r += (ReRhok_tmp * sin_tmp - ImRhok_tmp * cos_tmp) / Gz * tmp0;
                                tmp2i += (ImRhok_tmp * sin_tmp + ReRhok_tmp * cos_tmp) / Gz * tmp0;
                                tmp3r += (-ReRhok_tmp * sin_tmp - ImRhok_tmp * cos_tmp) / Gz * tmp0;
                                tmp3i += (-ImRhok_tmp * sin_tmp + ReRhok_tmp * cos_tmp) / Gz * tmp0;
                                *ReRhok.offset(k1 as isize) = PI4 * ReRhok_tmp / Gz2 * tmp0;
                                *ImRhok.offset(k1 as isize) = PI4 * ImRhok_tmp / Gz2 * tmp0;
                            }
                            k1 += 1;
                        }
                    }
                    'port_c_scope_10720: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_12002: {
                                (*in0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize] =
                                    *ReRhok.offset(k1 as isize);
                                (*in0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize] =
                                    *ImRhok.offset(k1 as isize);
                            }
                            k1 += 1;
                        }
                    }
                    fftw_execute(p0);
                    'port_c_scope_10722: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_11953: {
                                *ReRhok.offset(k1 as isize) =
                                    (*out0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize];
                                *ImRhok.offset(k1 as isize) =
                                    (*out0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize];
                            }
                            k1 += 1;
                        }
                    }
                    'port_c_scope_10723: {
                        k1 = 0 as ::core::ffi::c_int;
                        while k1 < CGlobals::Ngrid1 {
                            'port_c_scope_11768: {
                                if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                    sk1 = k1 as ::core::ffi::c_double;
                                } else {
                                    sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                                }
                                zz = sk1
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ReRhok.offset(k1 as isize) +=
                                    -PI2 * (zz * zz + 2.0f64 * z0 * zz) * tmp5r * tmp0
                                        - PI4 * tmp1r
                                        - PI4 * (zz - z1) * tmp2r
                                        - PI4 * (z1 - z0) * tmp3r;
                                *ImRhok.offset(k1 as isize) +=
                                    -PI2 * (zz * zz + 2.0f64 * z0 * zz) * tmp5i * tmp0
                                        - PI4 * tmp1i
                                        - PI4 * (zz - z1) * tmp2i
                                        - PI4 * (z1 - z0) * tmp3i;
                            }
                            k1 += 1;
                        }
                    }
                    nz_l = CGlobals::Ngrid1 / 2 as ::core::ffi::c_int + esm_nfit;
                    nz_r = CGlobals::Ngrid1 / 2 as ::core::ffi::c_int - esm_nfit;
                    z_l = CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize]
                        / CGlobals::Ngrid1 as ::core::ffi::c_double
                        * (nz_l - CGlobals::Ngrid1) as ::core::ffi::c_double;
                    z_r = CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize]
                        / CGlobals::Ngrid1 as ::core::ffi::c_double
                        * nz_r as ::core::ffi::c_double;
                    f1 = *ReRhok.offset(nz_r as isize);
                    f2 = *ReRhok.offset(nz_l as isize);
                    f3 = -PI4 * (z_r + z0) * tmp5r * tmp0 - PI4 * tmp2r;
                    f4 = -PI4 * (z_l + z0) * tmp5r * tmp0 - PI4 * tmp2r;
                    z_l += CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    a0 = (f1 * z_l * z_l * (z_l - 3.0f64 * z_r)
                        + z_r
                            * (f3 * z_l * z_l * (-z_l + z_r)
                                + z_r * (f2 * (3.0f64 * z_l - z_r) + f4 * z_l * (-z_l + z_r))))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a1 = (f3 * z_l * z_l * z_l
                        + z_l * (6.0f64 * f1 - 6.0f64 * f2 + (f3 + 2.0f64 * f4) * z_l) * z_r
                        - (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 + f4)
                            * z_l
                            * z_r
                            * z_r
                        - f4 * z_r * z_r * z_r)
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a2 = (-(3 as ::core::ffi::c_int) as ::core::ffi::c_double * f1 * (z_l + z_r)
                        + 3.0f64 * f2 * (z_l + z_r)
                        - (z_l - z_r)
                            * (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 * z_l
                                + f4 * z_l
                                + f3 * z_r
                                + 2 as ::core::ffi::c_int as ::core::ffi::c_double * f4 * z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a3 = (2.0f64 * f1 - 2.0f64 * f2 + (f3 + f4) * (z_l - z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    'port_c_scope_10737: {
                        k1 = nz_r;
                        while k1 <= nz_l {
                            'port_c_scope_11242: {
                                zz = k1 as ::core::ffi::c_double
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ReRhok.offset(k1 as isize) = a0 + (a1 + (a2 + a3 * zz) * zz) * zz;
                            }
                            k1 += 1;
                        }
                    }
                    z_l -= CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    f1 = *ImRhok.offset(nz_r as isize);
                    f2 = *ImRhok.offset(nz_l as isize);
                    f3 = -PI4 * (z_r + z0) * tmp5i * tmp0 - PI4 * tmp2i;
                    f4 = -PI4 * (z_l + z0) * tmp5i * tmp0 - PI4 * tmp2i;
                    z_l += CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [CGlobals::ESM_direction as usize];
                    a0 = (f1 * z_l * z_l * (z_l - 3.0f64 * z_r)
                        + z_r
                            * (f3 * z_l * z_l * (-z_l + z_r)
                                + z_r * (f2 * (3.0f64 * z_l - z_r) + f4 * z_l * (-z_l + z_r))))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a1 = (f3 * z_l * z_l * z_l
                        + z_l * (6.0f64 * f1 - 6.0f64 * f2 + (f3 + 2.0f64 * f4) * z_l) * z_r
                        - (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 + f4)
                            * z_l
                            * z_r
                            * z_r
                        - f4 * z_r * z_r * z_r)
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a2 = (-(3 as ::core::ffi::c_int) as ::core::ffi::c_double * f1 * (z_l + z_r)
                        + 3.0f64 * f2 * (z_l + z_r)
                        - (z_l - z_r)
                            * (2 as ::core::ffi::c_int as ::core::ffi::c_double * f3 * z_l
                                + f4 * z_l
                                + f3 * z_r
                                + 2 as ::core::ffi::c_int as ::core::ffi::c_double * f4 * z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    a3 = (2.0f64 * f1 - 2.0f64 * f2 + (f3 + f4) * (z_l - z_r))
                        / ((z_l - z_r) * (z_l - z_r) * (z_l - z_r));
                    'port_c_scope_10748: {
                        k1 = nz_r;
                        while k1 <= nz_l {
                            'port_c_scope_10752: {
                                zz = k1 as ::core::ffi::c_double
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [CGlobals::ESM_direction as usize]
                                    / CGlobals::Ngrid1 as ::core::ffi::c_double;
                                *ImRhok.offset(k1 as isize) = a0 + (a1 + (a2 + a3 * zz) * zz) * zz;
                            }
                            k1 += 1;
                        }
                    }
                }
            }
        }
    }
    fftw_destroy_plan(p0);
    fftw_cleanup();
    p0 = fftw_plan_dft_1d(
        CGlobals::Ngrid1,
        in0,
        out0,
        -(1 as ::core::ffi::c_int),
        FFTW_ESTIMATE,
    );
    'port_c_scope_10230: {
        BN_CB = 0 as ::core::ffi::c_int;
        while BN_CB < CGlobals::My_NumGridB_CB {
            'port_c_scope_10363: {
                'port_c_scope_10364: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_10602: {
                            (*in0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize] =
                                *ReRhok.offset((BN_CB + k1) as isize);
                            (*in0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize] =
                                *ImRhok.offset((BN_CB + k1) as isize);
                        }
                        k1 += 1;
                    }
                }
                fftw_execute(p0);
                'port_c_scope_10366: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_10542: {
                            *ReRhok.offset((BN_CB + k1) as isize) =
                                (*out0.offset(k1 as isize))[0 as ::core::ffi::c_int as usize];
                            *ImRhok.offset((BN_CB + k1) as isize) =
                                (*out0.offset(k1 as isize))[1 as ::core::ffi::c_int as usize];
                        }
                        k1 += 1;
                    }
                }
                'port_c_scope_10367: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < CGlobals::Ngrid1 {
                        'port_c_scope_10371: {
                            if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                sk1 = k1 as ::core::ffi::c_double;
                            } else {
                                sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                            }
                            Gz = sk1
                                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                    [CGlobals::ESM_direction as usize];
                            ReRhok_tmp = *ReRhok.offset((BN_CB + k1) as isize);
                            ImRhok_tmp = *ImRhok.offset((BN_CB + k1) as isize);
                            sin_tmp = sin(Gz * z0);
                            cos_tmp = cos(Gz * z0);
                            tmp1r = ReRhok_tmp * cos_tmp - ImRhok_tmp * sin_tmp;
                            tmp1i = ImRhok_tmp * cos_tmp + ReRhok_tmp * sin_tmp;
                            *ReRhok.offset((BN_CB + k1) as isize) =
                                tmp1r / CGlobals::Ngrid1 as ::core::ffi::c_double;
                            *ImRhok.offset((BN_CB + k1) as isize) =
                                tmp1i / CGlobals::Ngrid1 as ::core::ffi::c_double;
                        }
                        k1 += 1;
                    }
                }
            }
            BN_CB += CGlobals::Ngrid1;
        }
    }
    Get_Value_inReal(
        0 as ::core::ffi::c_int,
        CGlobals::dVHart_Grid_B,
        CGlobals::dVHart_Grid_B,
        ReRhok,
        ImRhok,
    );
    if fft_charge_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_10314: {
            let mut BN_AB: ::core::ffi::c_int = 0;
            'port_c_scope_10316: {
                BN_AB = 0 as ::core::ffi::c_int;
                while BN_AB < CGlobals::My_NumGridB_AB {
                    'port_c_scope_10320: {
                        *CGlobals::dVHart_Periodic_Grid_B.offset(BN_AB as isize) =
                            *CGlobals::dVHart_Grid_B.offset(BN_AB as isize);
                    }
                    BN_AB += 1;
                }
            }
        }
    }
    fftw_destroy_plan(p0);
    fftw_cleanup();
    fftw_free(in0 as *mut ::core::ffi::c_void);
    fftw_free(out0 as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn One_dim_FFT(
    mut fp: *mut FILE,
    mut sgn1: ::core::ffi::c_int,
    mut sgn2: ::core::ffi::c_int,
    mut k23: ::core::ffi::c_int,
    mut ReF2: *mut ::core::ffi::c_double,
    mut ImF2: *mut ::core::ffi::c_double,
    mut prefac: ::core::ffi::c_double,
) {
    let mut k1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut xcord: ::core::ffi::c_double = 0.;
    let mut tv11: ::core::ffi::c_double =
        CGlobals::tv[1 as ::core::ffi::c_int as usize][CGlobals::ESM_direction as usize];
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
    p = fftw_plan_dft_1d(CGlobals::Ngrid1, r#in, out, sgn2, FFTW_ESTIMATE);
    'port_c_scope_22804: {
        k1 = 0 as ::core::ffi::c_int;
        while k1 < CGlobals::Ngrid1 {
            'port_c_scope_22957: {
                (*r#in.offset(k1 as isize))[0 as ::core::ffi::c_int as usize] =
                    *ReF2.offset((k23 + k1) as isize);
                (*r#in.offset(k1 as isize))[1 as ::core::ffi::c_int as usize] =
                    *ImF2.offset((k23 + k1) as isize);
            }
            k1 += 1;
        }
    }
    fftw_execute(p);
    'port_c_scope_22806: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < CGlobals::Ngrid1 {
            'port_c_scope_22837: {
                if sgn1 == 1 as ::core::ffi::c_int {
                    'port_c_scope_22840: {
                        xcord = tv11 / CGlobals::Ngrid1 as ::core::ffi::c_double
                            * n1 as ::core::ffi::c_double
                            * 0.529177249f64;
                        fprintf(
                            fp,
                            b"   %4d  %12.9f  %12.9f \n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            n1,
                            xcord,
                            (*out.offset(n1 as isize))[0 as ::core::ffi::c_int as usize] * prefac,
                        );
                    }
                } else if sgn1 == 2 as ::core::ffi::c_int {
                    'port_c_scope_22843: {
                        *ReF2.offset((k23 + n1) as isize) =
                            (*out.offset(n1 as isize))[0 as ::core::ffi::c_int as usize];
                        *ImF2.offset((k23 + n1) as isize) =
                            (*out.offset(n1 as isize))[1 as ::core::ffi::c_int as usize];
                    }
                }
            }
            n1 += 1;
        }
    }
    fftw_destroy_plan(p);
    fftw_cleanup();
    fftw_free(r#in as *mut ::core::ffi::c_void);
    fftw_free(out as *mut ::core::ffi::c_void);
}
pub const FFTW_ESTIMATE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int;

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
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
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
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
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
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
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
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
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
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
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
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
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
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
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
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
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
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
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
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
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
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
        pub(super) static mut stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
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
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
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
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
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
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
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
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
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
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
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
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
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
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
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
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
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
pub struct ompi_request_t {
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
