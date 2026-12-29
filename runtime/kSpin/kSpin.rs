// Original source: source/kSpin.c, compiled with -DSIGMAEK (original object kSpin.o).
// /**********************************************************************
//   kSpin:
//
//   code for evaluating spin related properties
//   in momentum space of solid state materials.
//   Copyright (C), 2019-2026,
//   Hiroki Kotaka, Naoya Yamaguchi and Fumiyuki Ishii.
//   This software includes the work that is distributed
//   in version 3 of the GPL (GPLv3).
//
//   Log of kSpin:
//
//   10/Sep./2019   Released by Naoya Yamaguchi
//   10/Sep./2022   Modified by Naoya Yamaguchi
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;

    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn BandDispersion() -> ::core::ffi::c_int;
    fn GridCalc() -> ::core::ffi::c_int;
    fn FermiLoop() -> ::core::ffi::c_int;
    fn MulPOnly() -> ::core::ffi::c_int;
    fn dtime(t: *mut ::core::ffi::c_double);
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_string(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_char,
        defval: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn input_string2int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        nvals: ::core::ffi::c_int,
        strval: *mut *mut ::core::ffi::c_char,
        ivals: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn read_scfout(argv: *mut *mut ::core::ffi::c_char);
    fn free_scfout();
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
pub type kSpin = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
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

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut namelen: ::core::ffi::c_int = 0;
    let mut num_procs: ::core::ffi::c_int = 0;
    let mut myrank: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut Calc_Type: ::core::ffi::c_int = 0;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    MPI_Init(&raw mut argc, &raw mut argv);
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut num_procs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myrank);
    dtime(&raw mut TStime);
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_9214: {
            printf(
                b"\n******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b" kSpin:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" code for evaluating spin related properties\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" in momentum space of solid state materials.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b" Copyright (C), 2019-2026,\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" Hiroki Kotaka, Naoya Yamaguchi and Fumiyuki Ishii.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This software includes the work that is distributed\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" in version 3 of the GPL (GPLv3).\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b" \n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" Please cite the two following articles:\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" H. Kotaka, F. Ishii, M. Saito,\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b" Jpn. J. Appl. Phys. 52, 035204 (2013).\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b" DOI: 10.7567/JJAP.52.035204\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b" \n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b" N. Yamaguchi, F. Ishii,\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" Appl. Phys. Express 10, 123003 (2017).\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b" DOI: 10.7567/APEX.10.123003\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if argc == 1 as ::core::ffi::c_int {
        'port_c_scope_9192: {
            if myrank == 0 as ::core::ffi::c_int {
                printf(
                    b"\nCould not find an input file.\n\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            return 0 as ::core::ffi::c_int;
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    sprintf(
        &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
    );
    if input_open(&raw mut CGlobals::fname as *mut ::core::ffi::c_char) == 0 {
        'port_c_scope_9156: {
            MPI_Finalize();
            return 0 as ::core::ffi::c_int;
        }
    }
    input_string(
        b"Filename.scfout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"Filename.outdata\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut exec: [kSpin; 7] = [
        None,
        Some(AtomInfo),
        Some(CircularSearch),
        Some(BandDispersion),
        Some(GridCalc),
        Some(FermiLoop),
        Some(MulPOnly),
    ];
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"AtomInfo\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"CircularSearch\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"BandDispersion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"GridCalc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"FermiLoop\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[5 as ::core::ffi::c_int as usize] =
        b"MulPOnly\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    i_vec[5 as ::core::ffi::c_int as usize] = 6 as ::core::ffi::c_int;
    i = input_string2int(
        b"Calc.Type\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Calc_Type,
        6 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_close();
    if i < 0 as ::core::ffi::c_int {
        'port_c_scope_9015: {
            MPI_Finalize();
            return 0 as ::core::ffi::c_int;
        }
    }
    fp = fopen(
        &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_8953: {
            if myrank == 0 as ::core::ffi::c_int {
                printf(
                    b"\nInput filename is \"%s\"  \n\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                );
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_8954: {
            if myrank == 0 as ::core::ffi::c_int {
                printf(
                    b"Cannot open *.scfout File. \"%s\" is not found.\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            return 0 as ::core::ffi::c_int;
        }
    }
    sprintf(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
    );
    read_scfout(argv);
    if myrank == 0 as ::core::ffi::c_int {
        printf(
            b"\nStart \"%s\" Calculation (%d).  \n\0" as *const u8 as *const ::core::ffi::c_char,
            s_vec[(Calc_Type - 1 as ::core::ffi::c_int) as usize],
            Calc_Type,
        );
    }
    if CGlobals::Solver != 3 as ::core::ffi::c_int {
        'port_c_scope_8846: {
            puts(b"\0" as *const u8 as *const ::core::ffi::c_char);
            puts(
                b"\"kSpin\" is available only for the band calculation.\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_8847: {
            CGlobals::mode = exec[Calc_Type as usize];
            (*(&raw mut exec as *mut kSpin).offset(Calc_Type as isize))
                .expect("non-null function pointer")();
        }
    }
    free_scfout();
    if myrank == 0 as ::core::ffi::c_int {
        printf(
            b"############ CALC TIME ####################\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    dtime(&raw mut TEtime);
    if myrank == 0 as ::core::ffi::c_int {
        printf(
            b"  Total Calculation Time:%10.6lf (s)\n\0" as *const u8 as *const ::core::ffi::c_char,
            TEtime - TStime,
        );
    }
    if myrank == 0 as ::core::ffi::c_int {
        printf(
            b"###########################################\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    MPI_Finalize();
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn AtomInfo() -> ::core::ffi::c_int {
    puts(
        b"\"AtomInfo\" is not supported in this version of kSpin.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn CircularSearch() -> ::core::ffi::c_int {
    puts(
        b"\"CircularSearch\" is not supported in this version of kSpin.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    return 0 as ::core::ffi::c_int;
}

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{kSpin, ompi_predefined_communicator_t};
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut mode: kSpin;
    }
    unsafe extern "C" {
        pub(super) static mut TNO_MAX: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut E_Range: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut EIGEN: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_VecScale: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Data_MulP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nband: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spin_Dege: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut switch_Eigen_Newton: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut plane_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut kRange_3mesh: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut kRange_domain: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Valence_Electrons: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_NumOrbs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_core: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut version: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut order_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cc_vec: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_background: [::core::ffi::c_double; 4];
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
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
