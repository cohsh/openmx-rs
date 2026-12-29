// Original source: source/TRAN_Calc_GridBound.c.
// /**********************************************************************
//   TRAN_Calc_GridBound.c:
//
//   TRAN_Calc_GridBound.c is a subroutine to find the grid boundary region.
//
//   output: TRAN_region[] is changed
//           TRAN_grid_bound[2];
//
//   The boundary regions are defined by [0:TRAN_grid_bound[0]] and [TRAN_grid_bound[1]: Ngrid1-1]
//
//
//   Log of TRAN_Calc_GridBound.c:
//
//      24/July/2008  Released by H.Kino and T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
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

pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_GridBound(
    mut mpi_comm_level1: MPI_Comm,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Atom_Cut1: *mut ::core::ffi::c_double,
    mut Ngrid1: ::core::ffi::c_int,
    mut Grid_Origin: *mut ::core::ffi::c_double,
    mut Gxyz: *mut *mut ::core::ffi::c_double,
    mut tv: *mut [::core::ffi::c_double; 4],
    mut gtv: *mut [::core::ffi::c_double; 4],
    mut rgtv: *mut [::core::ffi::c_double; 4],
    mut Left_tv: *mut [::core::ffi::c_double; 4],
    mut Right_tv: *mut [::core::ffi::c_double; 4],
) {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut ct_AN2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_double = 0.;
    let mut rcutA: ::core::ffi::c_double = 0.;
    let mut rcutB: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut MinV: ::core::ffi::c_double = 0.;
    let mut MaxV: ::core::ffi::c_double = 0.;
    let mut MaxGridNum: ::core::ffi::c_int = 0;
    let mut R: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut b: [::core::ffi::c_double; 4] = [0.; 4];
    let mut c: [::core::ffi::c_double; 4] = [0.; 4];
    let mut v: [::core::ffi::c_double; 4] = [0.; 4];
    let mut coef: ::core::ffi::c_double = 0.;
    let mut Vec0: ::core::ffi::c_double = 0.;
    let mut Vec1: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(mpi_comm_level1, &raw mut myid);
    'port_c_scope_8741: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_10424: {
                R[i as usize] = (*tv.offset(1 as ::core::ffi::c_int as isize))[i as usize]
                    - (*Right_tv.offset(1 as ::core::ffi::c_int as isize))[i as usize];
            }
            i += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_10410: {
            printf(b"\n\n<TRAN_Calc_GridBound>\n\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    b[1 as ::core::ffi::c_int as usize] =
        (*tv.offset(2 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize];
    b[2 as ::core::ffi::c_int as usize] =
        (*tv.offset(2 as ::core::ffi::c_int as isize))[2 as ::core::ffi::c_int as usize];
    b[3 as ::core::ffi::c_int as usize] =
        (*tv.offset(2 as ::core::ffi::c_int as isize))[3 as ::core::ffi::c_int as usize];
    c[1 as ::core::ffi::c_int as usize] =
        (*tv.offset(3 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize];
    c[2 as ::core::ffi::c_int as usize] =
        (*tv.offset(3 as ::core::ffi::c_int as isize))[2 as ::core::ffi::c_int as usize];
    c[3 as ::core::ffi::c_int as usize] =
        (*tv.offset(3 as ::core::ffi::c_int as isize))[3 as ::core::ffi::c_int as usize];
    Cross_Product(
        &raw mut b as *mut ::core::ffi::c_double,
        &raw mut c as *mut ::core::ffi::c_double,
        &raw mut v as *mut ::core::ffi::c_double,
    );
    coef = 1.0f64
        / sqrt(fabs(Dot_Product(
            &raw mut v as *mut ::core::ffi::c_double,
            &raw mut v as *mut ::core::ffi::c_double,
        )));
    v[1 as ::core::ffi::c_int as usize] = coef * v[1 as ::core::ffi::c_int as usize];
    v[2 as ::core::ffi::c_int as usize] = coef * v[2 as ::core::ffi::c_int as usize];
    v[3 as ::core::ffi::c_int as usize] = coef * v[3 as ::core::ffi::c_int as usize];
    MinV = 1.0e+10f64;
    MaxV = -1.0e+10f64;
    'port_c_scope_8756: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= atomnum {
            'port_c_scope_9673: {
                if *CGlobals::TRAN_region.offset(ct_AN as isize) == 2 as ::core::ffi::c_int {
                    'port_c_scope_9676: {
                        wanA = *WhatSpecies.offset(ct_AN as isize);
                        rcutA = *Spe_Atom_Cut1.offset(wanA as isize);
                        Cxyz[1 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            + rcutA * v[1 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(1 as ::core::ffi::c_int as isize);
                        Cxyz[2 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            + rcutA * v[2 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(2 as ::core::ffi::c_int as isize);
                        Cxyz[3 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            + rcutA * v[3 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(3 as ::core::ffi::c_int as isize);
                        Vec0 = Dot_Product(
                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                            &raw mut *rgtv.offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        ) * 0.5f64
                            / PI;
                        Cxyz[1 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            - rcutA * v[1 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(1 as ::core::ffi::c_int as isize);
                        Cxyz[2 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - rcutA * v[2 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(2 as ::core::ffi::c_int as isize);
                        Cxyz[3 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - rcutA * v[3 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(3 as ::core::ffi::c_int as isize);
                        Vec1 = Dot_Product(
                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                            &raw mut *rgtv.offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        ) * 0.5f64
                            / PI;
                        if Vec0 < MinV {
                            MinV = Vec0;
                        }
                        if Vec1 < MinV {
                            MinV = Vec1;
                        }
                        if MaxV < Vec0 {
                            MaxV = Vec0;
                        }
                        if MaxV < Vec1 {
                            MaxV = Vec1;
                        }
                        ct_AN2 = 1 as ::core::ffi::c_int;
                        po = 0 as ::core::ffi::c_int;
                        loop {
                            'port_c_scope_9694: {
                                if *CGlobals::TRAN_region.offset(ct_AN2 as isize)
                                    == 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_9710: {
                                        wanB = *WhatSpecies.offset(ct_AN2 as isize);
                                        rcutB = *Spe_Atom_Cut1.offset(wanB as isize);
                                        dx = *(*Gxyz.offset(ct_AN as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            - (*(*Gxyz.offset(ct_AN2 as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                - (*Left_tv
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    [1 as ::core::ffi::c_int as usize]);
                                        dy = *(*Gxyz.offset(ct_AN as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            - (*(*Gxyz.offset(ct_AN2 as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                - (*Left_tv
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    [2 as ::core::ffi::c_int as usize]);
                                        dz = *(*Gxyz.offset(ct_AN as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            - (*(*Gxyz.offset(ct_AN2 as isize))
                                                .offset(3 as ::core::ffi::c_int as isize)
                                                - (*Left_tv
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    [3 as ::core::ffi::c_int as usize]);
                                        r = sqrt(dx * dx + dy * dy + dz * dz);
                                        if r < rcutA + rcutB {
                                            'port_c_scope_9719: {
                                                *CGlobals::TRAN_region.offset(ct_AN as isize) +=
                                                    10 as ::core::ffi::c_int;
                                                po = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                    }
                                }
                                ct_AN2 += 1;
                            }
                            if !(po == 0 as ::core::ffi::c_int && ct_AN2 <= atomnum) {
                                break;
                            }
                        }
                    }
                }
            }
            ct_AN += 1;
        }
    }
    Vec0 = fabs(
        Dot_Product(
            &raw mut *Left_tv.offset(1 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_double,
            &raw mut *rgtv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ) * 0.5f64
            / PI,
    );
    CGlobals::TRAN_grid_bound[0 as ::core::ffi::c_int as usize] =
        (MaxV - Vec0) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    MinV = 1.0e+10f64;
    MaxV = -1.0e+10f64;
    MaxGridNum = (Dot_Product(
        &raw mut *tv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *rgtv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    ) * 0.5f64
        / PI) as ::core::ffi::c_int;
    'port_c_scope_8762: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= atomnum {
            'port_c_scope_9104: {
                if *CGlobals::TRAN_region.offset(ct_AN as isize) == 3 as ::core::ffi::c_int {
                    'port_c_scope_9107: {
                        wanA = *WhatSpecies.offset(ct_AN as isize);
                        rcutA = *Spe_Atom_Cut1.offset(wanA as isize);
                        Cxyz[1 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            + rcutA * v[1 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(1 as ::core::ffi::c_int as isize);
                        Cxyz[2 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            + rcutA * v[2 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(2 as ::core::ffi::c_int as isize);
                        Cxyz[3 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            + rcutA * v[3 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(3 as ::core::ffi::c_int as isize);
                        Vec0 = Dot_Product(
                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                            &raw mut *rgtv.offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        ) * 0.5f64
                            / PI;
                        Cxyz[1 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            - rcutA * v[1 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(1 as ::core::ffi::c_int as isize);
                        Cxyz[2 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - rcutA * v[2 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(2 as ::core::ffi::c_int as isize);
                        Cxyz[3 as ::core::ffi::c_int as usize] = *(*Gxyz.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - rcutA * v[3 as ::core::ffi::c_int as usize]
                            - *Grid_Origin.offset(3 as ::core::ffi::c_int as isize);
                        Vec1 = Dot_Product(
                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                            &raw mut *rgtv.offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        ) * 0.5f64
                            / PI;
                        if Vec0 < MinV {
                            MinV = Vec0;
                        }
                        if Vec1 < MinV {
                            MinV = Vec1;
                        }
                        if MaxV < Vec0 {
                            MaxV = Vec0;
                        }
                        if MaxV < Vec1 {
                            MaxV = Vec1;
                        }
                        ct_AN2 = 1 as ::core::ffi::c_int;
                        po = 0 as ::core::ffi::c_int;
                        loop {
                            'port_c_scope_9125: {
                                if *CGlobals::TRAN_region.offset(ct_AN2 as isize)
                                    == 3 as ::core::ffi::c_int
                                {
                                    'port_c_scope_9143: {
                                        wanB = *WhatSpecies.offset(ct_AN2 as isize);
                                        rcutB = *Spe_Atom_Cut1.offset(wanB as isize);
                                        dx = *(*Gxyz.offset(ct_AN as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            - (*(*Gxyz.offset(ct_AN2 as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                + (*Right_tv
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    [1 as ::core::ffi::c_int as usize]);
                                        dy = *(*Gxyz.offset(ct_AN as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            - (*(*Gxyz.offset(ct_AN2 as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                + (*Right_tv
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    [2 as ::core::ffi::c_int as usize]);
                                        dz = *(*Gxyz.offset(ct_AN as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            - (*(*Gxyz.offset(ct_AN2 as isize))
                                                .offset(3 as ::core::ffi::c_int as isize)
                                                + (*Right_tv
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    [3 as ::core::ffi::c_int as usize]);
                                        r = sqrt(dx * dx + dy * dy + dz * dz);
                                        if r < rcutA + rcutB {
                                            'port_c_scope_9152: {
                                                *CGlobals::TRAN_region.offset(ct_AN as isize) +=
                                                    10 as ::core::ffi::c_int;
                                                po = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                    }
                                }
                                ct_AN2 += 1;
                            }
                            if !(po == 0 as ::core::ffi::c_int && ct_AN2 <= atomnum) {
                                break;
                            }
                        }
                    }
                }
            }
            ct_AN += 1;
        }
    }
    Vec0 = fabs(
        Dot_Product(
            &raw mut *Right_tv.offset(1 as ::core::ffi::c_int as isize)
                as *mut ::core::ffi::c_double,
            &raw mut *rgtv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ) * 0.5f64
            / PI,
    );
    CGlobals::TRAN_grid_bound[1 as ::core::ffi::c_int as usize] =
        (MinV + Vec0) as ::core::ffi::c_int;
    if myid == Host_ID {
        'port_c_scope_8767: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"The extended cell consists of Left0-Center-Right0.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"The cells of left and right reads are connected as.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"...|Left2|Left1|Left0-Center-Right0|Right1|Right2...\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"Each atom in the extended cell is assigned as follows:\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"where '12' and '2' mean that they are in 'Left0', and\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"'12' has overlap with atoms in the Left1,\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"and '13' and '3' mean that they are in 'Right0', and\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"'13' has overlap with atoms in the 'Right1', and also\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"'1' means atom in the 'Center'.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"********************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            'port_c_scope_8790: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= atomnum {
                    'port_c_scope_8802: {
                        if ct_AN < 10 as ::core::ffi::c_int {
                            printf(
                                b"Atom%d  =%3d \0" as *const u8 as *const ::core::ffi::c_char,
                                ct_AN,
                                *CGlobals::TRAN_region.offset(ct_AN as isize),
                            );
                        } else if ct_AN < 100 as ::core::ffi::c_int {
                            printf(
                                b"Atom%d =%3d \0" as *const u8 as *const ::core::ffi::c_char,
                                ct_AN,
                                *CGlobals::TRAN_region.offset(ct_AN as isize),
                            );
                        } else if ct_AN < 1000 as ::core::ffi::c_int {
                            printf(
                                b"Atom%d=%3d \0" as *const u8 as *const ::core::ffi::c_char,
                                ct_AN,
                                *CGlobals::TRAN_region.offset(ct_AN as isize),
                            );
                        }
                        if ct_AN % 7 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                    }
                    ct_AN += 1;
                }
            }
            printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
}
unsafe extern "C" fn Cross_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
    mut c: *mut ::core::ffi::c_double,
) {
    *c.offset(1 as ::core::ffi::c_int as isize) = *a.offset(2 as ::core::ffi::c_int as isize)
        * *b.offset(3 as ::core::ffi::c_int as isize)
        - *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize);
    *c.offset(2 as ::core::ffi::c_int as isize) = *a.offset(3 as ::core::ffi::c_int as isize)
        * *b.offset(1 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    *c.offset(3 as ::core::ffi::c_int as isize) = *a.offset(1 as ::core::ffi::c_int as isize)
        * *b.offset(2 as ::core::ffi::c_int as isize)
        - *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn Dot_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut sum: ::core::ffi::c_double = 0.;
    sum = *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize)
        + *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize)
        + *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    return sum;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{dcomplex, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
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
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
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
