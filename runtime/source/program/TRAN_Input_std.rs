// Original source: source/TRAN_Input_std.c.
// /**********************************************************************
//   TRAN_Input_std.c:
//
//   TRAN_Input_std.c is a subroutine to read the input data.
//
//   Log of TRAN_Input_std.c:
//
//      24/July/2008  Released by H.Kino and T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn input_logical(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_double(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_double,
        defval: ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_string(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_char,
        defval: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn input_doublev(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_double,
        defval: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_intv(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_int,
        defval: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_string2int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        nvals: ::core::ffi::c_int,
        strval: *mut *mut ::core::ffi::c_char,
        ivals: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn TRAN_Apply_Bias2e(
        comm1: MPI_Comm,
        side: ::core::ffi::c_int,
        voltage: ::core::ffi::c_double,
        TRAN_eV2Hartree: ::core::ffi::c_double,
        SpinP_switch: ::core::ffi::c_int,
        atomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        FNAN: *mut ::core::ffi::c_int,
        natn: *mut *mut ::core::ffi::c_int,
        Ngrid1: ::core::ffi::c_int,
        Ngrid2: ::core::ffi::c_int,
        Ngrid3: ::core::ffi::c_int,
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        ChemP: *mut ::core::ffi::c_double,
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        dVHart_Grid: *mut ::core::ffi::c_double,
    );
    fn TRAN_Credit(comm1: MPI_Comm);
    fn TRAN_RestartFile(
        comm1: MPI_Comm,
        mode: *mut ::core::ffi::c_char,
        position: *mut ::core::ffi::c_char,
        filepath: *mut ::core::ffi::c_char,
        filename: *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn TRAN_Set_IntegPath(
        comm1: MPI_Comm,
        TRAN_eV2Hartree: ::core::ffi::c_double,
        kBvalue: ::core::ffi::c_double,
        Electronic_Temperature: ::core::ffi::c_double,
    );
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Input_std(
    mut comm1: MPI_Comm,
    mut Solver: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut filepath: *mut ::core::ffi::c_char,
    mut kBvalue: ::core::ffi::c_double,
    mut TRAN_eV2Hartree: ::core::ffi::c_double,
    mut Electronic_Temperature: ::core::ffi::c_double,
    mut output_hks: *mut ::core::ffi::c_int,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut buf: [::core::ffi::c_char; 256] = [0; 256];
    let mut myid: ::core::ffi::c_int = 0;
    let mut TRAN_Analysis_Dummy: ::core::ffi::c_int = 0;
    MPI_Comm_rank(comm1, &raw mut myid);
    input_logical(
        b"NEGF.Output_HKS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_output_hks,
        0 as ::core::ffi::c_int,
    );
    *output_hks = CGlobals::TRAN_output_hks;
    input_string(
        b"NEGF.filename.HKS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_hksoutfilename as *mut ::core::ffi::c_char,
        b"NEGF.hks\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_logical(
        b"NEGF.Output.for.TranMain\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_output_TranMain,
        0 as ::core::ffi::c_int,
    );
    if Solver != 4 as ::core::ffi::c_int {
        'port_c_scope_10516: {
            return;
        }
    }
    TRAN_Credit(comm1);
    input_string(
        b"NEGF.filename.hks.l\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut *(&raw mut CGlobals::TRAN_hksfilename as *mut [::core::ffi::c_char; 500])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"NEGF.hks.l\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"NEGF.filename.hks.r\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut *(&raw mut CGlobals::TRAN_hksfilename as *mut [::core::ffi::c_char; 500])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"NEGF.hks.r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    TRAN_RestartFile(
        comm1,
        b"read\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        filepath,
        &raw mut *(&raw mut CGlobals::TRAN_hksfilename as *mut [::core::ffi::c_char; 500])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
    );
    TRAN_RestartFile(
        comm1,
        b"read\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        filepath,
        &raw mut *(&raw mut CGlobals::TRAN_hksfilename as *mut [::core::ffi::c_char; 500])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
    );
    po = 0 as ::core::ffi::c_int;
    'port_c_scope_8858: {
        i = 2 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_10312: {
                if 1.0e-10f64
                    < fabs(
                        CGlobals::tv_e[0 as ::core::ffi::c_int as usize][i as usize]
                            [1 as ::core::ffi::c_int as usize]
                            - CGlobals::tv_e[1 as ::core::ffi::c_int as usize][i as usize]
                                [1 as ::core::ffi::c_int as usize],
                    )
                {
                    po = 1 as ::core::ffi::c_int;
                }
                if 1.0e-10f64
                    < fabs(
                        CGlobals::tv_e[0 as ::core::ffi::c_int as usize][i as usize]
                            [2 as ::core::ffi::c_int as usize]
                            - CGlobals::tv_e[1 as ::core::ffi::c_int as usize][i as usize]
                                [2 as ::core::ffi::c_int as usize],
                    )
                {
                    po = 1 as ::core::ffi::c_int;
                }
                if 1.0e-10f64
                    < fabs(
                        CGlobals::tv_e[0 as ::core::ffi::c_int as usize][i as usize]
                            [3 as ::core::ffi::c_int as usize]
                            - CGlobals::tv_e[1 as ::core::ffi::c_int as usize][i as usize]
                                [3 as ::core::ffi::c_int as usize],
                    )
                {
                    po = 1 as ::core::ffi::c_int;
                }
            }
            i += 1;
        }
    }
    if po == 1 as ::core::ffi::c_int {
        'port_c_scope_10282: {
            if myid == Host_ID {
                'port_c_scope_10294: {
                    printf(
                        b"Warning: The b- or c-axis of the unit cell for the left lead is not same as that for the right lead.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if myid == Host_ID {
        'port_c_scope_10235: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"Intrinsic chemical potential (eV) of the leads\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Left lead:  %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize] * TRAN_eV2Hartree,
            );
            printf(
                b"  Right lead: %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ChemP_e[1 as ::core::ffi::c_int as usize] * TRAN_eV2Hartree,
            );
        }
    }
    if SpinP_switch != CGlobals::SpinP_switch_e[0 as ::core::ffi::c_int as usize]
        || SpinP_switch != CGlobals::SpinP_switch_e[1 as ::core::ffi::c_int as usize]
    {
        'port_c_scope_10193: {
            if myid == Host_ID {
                'port_c_scope_10205: {
                    printf(
                        b"scf.SpinPolarization conflicts between leads or lead and center.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_int(
        b"NEGF.Surfgreen.iterationmax\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::tran_surfgreen_iteration_max,
        600 as ::core::ffi::c_int,
    );
    input_double(
        b"NEGF.Surfgreen.convergeeps\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::tran_surfgreen_eps,
        1.0e-12f64,
    );
    i_vec2[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec2[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_intv(
        b"NEGF.scf.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::TRAN_Kspace_grid2 = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::TRAN_Kspace_grid3 = i_vec[1 as ::core::ffi::c_int as usize];
    if CGlobals::TRAN_Kspace_grid2 <= 0 as ::core::ffi::c_int {
        'port_c_scope_10112: {
            if myid == Host_ID {
                'port_c_scope_10124: {
                    printf(
                        b"NEGF.scf.Kgrid should be over 1\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::TRAN_Kspace_grid3 <= 0 as ::core::ffi::c_int {
        'port_c_scope_10085: {
            if myid == Host_ID {
                'port_c_scope_10097: {
                    printf(
                        b"NEGF.scf.Kgrid should be over 1\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::TRAN_Poisson_flag = 1 as ::core::ffi::c_int;
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"FD\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"FFT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"FDG\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"NEGF.Poisson.Solver\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_Poisson_flag,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_double(
        b"NEGF.Poisson_Gparazero.scaling\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_Poisson_Gpara_Scaling,
        1.0f64,
    );
    input_int(
        b"NEGF.FFTE.Num.Buffer.Cells\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_FFTE_CpyNum,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"NEGF.SCF.Iter.Band\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_SCF_Iter_Band,
        10 as ::core::ffi::c_int,
    );
    input_double(
        b"NEGF.Mixing.H.Boundary\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_mixweight_H_at_boundary,
        -1.0f64,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"fix\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"free\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"NEGF.ChemP.Band\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_ChemP_Band,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    input_string2int(
        b"NEGF.Band2NEGF.Hartree\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_Band2NEGF_Hartree,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    CGlobals::TRAN_integration = 0 as ::core::ffi::c_int;
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"CF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"OLD\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"NEGF.Integration\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_integration,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_logical(
        b"NEGF.tran.analysis\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_analysis,
        1 as ::core::ffi::c_int,
    );
    input_logical(
        b"NEGF.tran.channel\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut TRAN_Analysis_Dummy,
        0 as ::core::ffi::c_int,
    );
    if TRAN_Analysis_Dummy == 1 as ::core::ffi::c_int
        && CGlobals::TRAN_analysis != 1 as ::core::ffi::c_int
    {
        'port_c_scope_9819: {
            CGlobals::TRAN_analysis = 1 as ::core::ffi::c_int;
            if myid == Host_ID {
                printf(
                    b"Since NEGF.tran.channel is on, NEGF.tran.analysis is automatically set to on.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    input_logical(
        b"NEGF.tran.CurrentDensity\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut TRAN_Analysis_Dummy,
        0 as ::core::ffi::c_int,
    );
    if TRAN_Analysis_Dummy == 1 as ::core::ffi::c_int
        && CGlobals::TRAN_analysis != 1 as ::core::ffi::c_int
    {
        'port_c_scope_9784: {
            CGlobals::TRAN_analysis = 1 as ::core::ffi::c_int;
            if myid == Host_ID {
                printf(
                    b"Since NEGF.tran.CurrentDensity is on, NEGF.tran.analysis is automatically set to on.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    input_logical(
        b"NEGF.OffDiagonalCurrent\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut TRAN_Analysis_Dummy,
        0 as ::core::ffi::c_int,
    );
    if TRAN_Analysis_Dummy == 1 as ::core::ffi::c_int
        && CGlobals::TRAN_analysis != 1 as ::core::ffi::c_int
    {
        'port_c_scope_9748: {
            CGlobals::TRAN_analysis = 1 as ::core::ffi::c_int;
            if myid == Host_ID {
                printf(
                    b"Since NEGF.OffDiagonalCurrent is on, NEGF.tran.analysis is automatically set to on.\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
    }
    i = 0 as ::core::ffi::c_int;
    s_vec[i as usize] =
        b"OFF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 0 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"ON\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 1 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"Periodic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 2 as ::core::ffi::c_int;
    i += 1;
    input_string2int(
        b"NEGF.tran.SCF.skip\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TRAN_SCF_skip,
        i,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    i_vec2[0 as ::core::ffi::c_int as usize] = CGlobals::TRAN_Kspace_grid2;
    i_vec2[1 as ::core::ffi::c_int as usize] = CGlobals::TRAN_Kspace_grid3;
    input_intv(
        b"NEGF.tran.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::TRAN_TKspace_grid2 = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::TRAN_TKspace_grid3 = i_vec[1 as ::core::ffi::c_int as usize];
    if CGlobals::TRAN_TKspace_grid2 <= 0 as ::core::ffi::c_int {
        'port_c_scope_9603: {
            if myid == Host_ID {
                'port_c_scope_9615: {
                    printf(
                        b"NEGF.tran.Kgrid should be over 1\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::TRAN_TKspace_grid3 <= 0 as ::core::ffi::c_int {
        'port_c_scope_9575: {
            if myid == Host_ID {
                'port_c_scope_9587: {
                    printf(
                        b"NEGF.tran.Kgrid should be over 1\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_logical(
        b"NEGF.bias.apply\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::tran_bias_apply,
        1 as ::core::ffi::c_int,
    );
    input_logical(
        b"NEGF.NonSCF.bias\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::tran_NonSCF_bias,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::tran_bias_apply != 0 {
        'port_c_scope_9500: {
            let mut tmp: ::core::ffi::c_double = 0.;
            input_double(
                b"NEGF.bias.voltage\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut tmp,
                0.0f64,
            );
            CGlobals::tran_biasvoltage_e[0 as ::core::ffi::c_int as usize] =
                -0.5f64 * tmp / TRAN_eV2Hartree;
            CGlobals::tran_biasvoltage_e[1 as ::core::ffi::c_int as usize] =
                0.5f64 * tmp / TRAN_eV2Hartree;
        }
    } else {
        'port_c_scope_9501: {
            CGlobals::tran_biasvoltage_e[0 as ::core::ffi::c_int as usize] = 0.0f64;
            CGlobals::tran_biasvoltage_e[1 as ::core::ffi::c_int as usize] = 0.0f64;
        }
    }
    if CGlobals::tran_bias_apply != 0 {
        'port_c_scope_9271: {
            let mut side: ::core::ffi::c_int = 0;
            side = 0 as ::core::ffi::c_int;
            TRAN_Apply_Bias2e(
                comm1,
                side,
                CGlobals::tran_biasvoltage_e[side as usize],
                TRAN_eV2Hartree,
                CGlobals::SpinP_switch_e[side as usize],
                CGlobals::atomnum_e[side as usize],
                CGlobals::WhatSpecies_e[side as usize],
                CGlobals::Spe_Total_CNO_e[side as usize],
                CGlobals::FNAN_e[side as usize],
                CGlobals::natn_e[side as usize],
                CGlobals::Ngrid1_e[side as usize],
                CGlobals::Ngrid2_e[side as usize],
                CGlobals::Ngrid3_e[side as usize],
                *CGlobals::OLP_e[side as usize].offset(0 as ::core::ffi::c_int as isize),
                (&raw mut CGlobals::ChemP_e as *mut ::core::ffi::c_double).offset(side as isize)
                    as *mut ::core::ffi::c_double,
                CGlobals::H_e[side as usize],
                CGlobals::dVHart_Grid_e[side as usize],
            );
            side = 1 as ::core::ffi::c_int;
            TRAN_Apply_Bias2e(
                comm1,
                side,
                CGlobals::tran_biasvoltage_e[side as usize],
                TRAN_eV2Hartree,
                CGlobals::SpinP_switch_e[side as usize],
                CGlobals::atomnum_e[side as usize],
                CGlobals::WhatSpecies_e[side as usize],
                CGlobals::Spe_Total_CNO_e[side as usize],
                CGlobals::FNAN_e[side as usize],
                CGlobals::natn_e[side as usize],
                CGlobals::Ngrid1_e[side as usize],
                CGlobals::Ngrid2_e[side as usize],
                CGlobals::Ngrid3_e[side as usize],
                *CGlobals::OLP_e[side as usize].offset(0 as ::core::ffi::c_int as isize),
                (&raw mut CGlobals::ChemP_e as *mut ::core::ffi::c_double).offset(side as isize)
                    as *mut ::core::ffi::c_double,
                CGlobals::H_e[side as usize],
                CGlobals::dVHart_Grid_e[side as usize],
            );
        }
    }
    if CGlobals::TRAN_Poisson_flag == 3 as ::core::ffi::c_int {
        'port_c_scope_9194: {
            r_vec[0 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
            input_doublev(
                b"NEGF.gate.voltage\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut CGlobals::tran_gate_voltage as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            CGlobals::tran_gate_voltage[0 as ::core::ffi::c_int as usize] /= TRAN_eV2Hartree;
            CGlobals::tran_gate_voltage[1 as ::core::ffi::c_int as usize] /= TRAN_eV2Hartree;
        }
    } else {
        'port_c_scope_9195: {
            r_vec[0 as ::core::ffi::c_int as usize] = 0.0f64;
            input_doublev(
                b"NEGF.gate.voltage\0" as *const u8 as *const ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::tran_gate_voltage as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            CGlobals::tran_gate_voltage[0 as ::core::ffi::c_int as usize] /= TRAN_eV2Hartree;
        }
    }
    i = 0 as ::core::ffi::c_int;
    let fresh0 = i;
    i = i + 1;
    r_vec[fresh0 as usize] = -10.0f64;
    let fresh1 = i;
    i = i + 1;
    r_vec[fresh1 as usize] = 10.0f64;
    let fresh2 = i;
    i = i + 1;
    r_vec[fresh2 as usize] = 5.0e-3f64;
    input_doublev(
        b"NEGF.Dos.energyrange\0" as *const u8 as *const ::core::ffi::c_char,
        i,
        &raw mut CGlobals::tran_dos_energyrange as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    CGlobals::tran_dos_energyrange[0 as ::core::ffi::c_int as usize] /= TRAN_eV2Hartree;
    CGlobals::tran_dos_energyrange[1 as ::core::ffi::c_int as usize] /= TRAN_eV2Hartree;
    CGlobals::tran_dos_energyrange[2 as ::core::ffi::c_int as usize] /= TRAN_eV2Hartree;
    input_int(
        b"NEGF.Dos.energy.div\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::tran_dos_energydiv,
        200 as ::core::ffi::c_int,
    );
    i_vec2[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec2[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_intv(
        b"NEGF.Dos.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::TRAN_dos_Kspace_grid2 = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::TRAN_dos_Kspace_grid3 = i_vec[1 as ::core::ffi::c_int as usize];
    input_double(
        b"NEGF.bias.neq.im.energy\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Tran_bias_neq_im_energy,
        1.0e-2f64,
    );
    if CGlobals::Tran_bias_neq_im_energy < 0.0f64 {
        'port_c_scope_9044: {
            if myid == Host_ID {
                printf(
                    b"NEGF.bias.neq.im.energy should be positive.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::Tran_bias_neq_im_energy /= TRAN_eV2Hartree;
    input_double(
        b"NEGF.bias.neq.energy.step\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Tran_bias_neq_energy_step,
        0.02f64,
    );
    if CGlobals::Tran_bias_neq_energy_step < 0.0f64 {
        'port_c_scope_8999: {
            if myid == Host_ID {
                printf(
                    b"NEGF.bias.neq.energy.step should be positive.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::Tran_bias_neq_energy_step /= TRAN_eV2Hartree;
    input_double(
        b"NEGF.bias.neq.cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Tran_bias_neq_cutoff,
        1.0e-8f64,
    );
    input_int(
        b"NEGF.Num.Poles\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::tran_num_poles,
        150 as ::core::ffi::c_int,
    );
    TRAN_Set_IntegPath(comm1, TRAN_eV2Hartree, kBvalue, Electronic_Temperature);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::dcomplex;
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
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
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
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut TRAN_dos_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid2: ::core::ffi::c_int;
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
