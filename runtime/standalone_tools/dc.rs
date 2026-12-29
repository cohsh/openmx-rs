// Original source: source/dc.c.
// /*************************************************************************
//   dc.c:
//
//   dc.c is a program to calculate dc-current tensor which is the the second
//   order optical response, such as shift current, within  collinear and
//   non-collinear DFT. The hamiltnonian is read from a scfout file.
//
//   Log of dc.c:
//
//      20/Dec./2025  Released by T. Ozaki
//
// **************************************************************************/
#![allow(
    clippy::missing_safety_doc,
    clashing_extern_declarations,
    suspicious_runtime_symbol_definitions
)]
extern "C" {

    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn erf(_: ::core::ffi::c_double) -> ::core::ffi::c_double;

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn read_scfout(argv: *mut *mut ::core::ffi::c_char);
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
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
    fn input_intv(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_int,
        defval: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        alpha: *mut dcomplex,
        A: *mut dcomplex,
        LDA: *mut ::core::ffi::c_int,
        B: *mut dcomplex,
        LDB: *mut ::core::ffi::c_int,
        beta: *mut dcomplex,
        C: *mut dcomplex,
        LDC: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dgetrf_(
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        A: *mut ::core::ffi::c_double,
        LDA: *mut ::core::ffi::c_int,
        IPIV: *mut ::core::ffi::c_int,
        INFO: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dgetri_(
        N: *mut ::core::ffi::c_int,
        A: *mut ::core::ffi::c_double,
        LDA: *mut ::core::ffi::c_int,
        IPIV: *mut ::core::ffi::c_int,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut ::core::ffi::c_int,
        INFO: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: Option<
            unsafe extern "C" fn(
                *const ::core::ffi::c_void,
                *const ::core::ffi::c_void,
            ) -> ::core::ffi::c_int,
        >,
    ) -> ::core::ffi::c_int;
    fn omp_get_wtime() -> ::core::ffi::c_int;
    fn zhegvx_(
        itype: *mut ::core::ffi::c_int,
        jobz: *mut ::core::ffi::c_char,
        range: *mut ::core::ffi::c_char,
        uplo: *mut ::core::ffi::c_char,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        b: *mut dcomplex,
        ldb: *mut ::core::ffi::c_int,
        vl: *mut ::core::ffi::c_double,
        vu: *mut ::core::ffi::c_double,
        il: *mut ::core::ffi::c_int,
        iu: *mut ::core::ffi::c_int,
        abstol: *mut ::core::ffi::c_double,
        m: *mut ::core::ffi::c_int,
        w: *mut ::core::ffi::c_double,
        z__: *mut dcomplex,
        ldz: *mut ::core::ffi::c_int,
        work: *mut dcomplex,
        lwork: *mut ::core::ffi::c_int,
        rwork: *mut ::core::ffi::c_double,
        iwork: *mut ::core::ffi::c_int,
        ifail: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn exit(_: ::core::ffi::c_int) -> !;
    fn malloc(_: ::core::ffi::c_ulong) -> *mut ::core::ffi::c_void;
    fn free(_: *mut ::core::ffi::c_void);
    fn strcasecmp(
        _: *const ::core::ffi::c_char,
        _: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn realloc(_: *mut ::core::ffi::c_void, _: ::core::ffi::c_ulong) -> *mut ::core::ffi::c_void;
    fn memcpy(
        _: *mut ::core::ffi::c_void,
        _: *const ::core::ffi::c_void,
        _: ::core::ffi::c_ulong,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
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
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MPI_IN_PLACE: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const print_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const AU2Debye: ::core::ffi::c_double = 2.54174776f64;
pub const AU2Mucm: ::core::ffi::c_double = 5721.52891433f64;
pub const conductivity_unit: ::core::ffi::c_double = 4599847.9907856912f64;
pub const MIN_VAL: ::core::ffi::c_double = 1.0e-12f64;
macro_rules! MIN {
    ($x:expr) => {
        if $x < MIN_VAL {
            MIN_VAL
        } else {
            $x
        }
    };
}
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;

pub unsafe extern "C" fn Complex(
    mut re: ::core::ffi::c_double,
    mut im: ::core::ffi::c_double,
) -> dcomplex {
    return dcomplex { r: re, i: im };
}
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Init(&raw mut argc, &raw mut argv);
    if ::core::mem::size_of::<dcomplex>() as usize
        != (2 as usize).wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as usize)
    {
        'port_c_scope_32524: {
            printf(
                b"Error 1: 'dc' does not work properly in your computational environment.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    MPI_Comm_rank(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut myid,
    );
    if myid == Host_ID {
        'port_c_scope_32448: {
            printf(
                b"\n******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b" dc:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" code for calculating the DC current tensor in the 2nd order response.\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b" Copyright (C), 2026, Taisuke Ozaki\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is free software, and you are welcome to\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" redistribute it under the constitution of the GNU-GPLv3.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    Input_para(*argv.offset(2 as ::core::ffi::c_int as isize));
    read_scfout(argv);
    allocate_free_arrays(
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    Set_Kpoints();
    if myid == Host_ID {
        'port_c_scope_32413: {
            printf(
                b"\n\nThe calculation starts...\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_32387: {
            DC_col(
                2 as ::core::ffi::c_int,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_32388: {
            DC_noncol(
                2 as ::core::ffi::c_int,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
        }
    }
    allocate_free_arrays(
        b"free\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if myid == Host_ID {
        'port_c_scope_32367: {
            printf(
                b"\n\nThe calculation finished successfully.\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn DC_col(mut pth: ::core::ffi::c_int, mut fname: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mm: ::core::ffi::c_int = 0;
    let mut ms: ::core::ffi::c_int = 0;
    let mut me: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Ii: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut xyz: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kloop_s: ::core::ffi::c_int = 0;
    let mut kloop_e: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut omg: ::core::ffi::c_int = 0;
    let mut Nxyz: [::core::ffi::c_int; 6] = [0; 6];
    let mut eta_loop: ::core::ffi::c_int = 0;
    let mut l0: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut p02: ::core::ffi::c_int = 0;
    let mut m02: ::core::ffi::c_int = 0;
    let mut q02: ::core::ffi::c_int = 0;
    let mut p12: ::core::ffi::c_int = 0;
    let mut m12: ::core::ffi::c_int = 0;
    let mut q12: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eta: ::core::ffi::c_double = 0.;
    let mut Bi: ::core::ffi::c_double = 0.;
    let mut alphai: ::core::ffi::c_double = 0.;
    let mut betai: ::core::ffi::c_double = 0.;
    let mut dEcut: ::core::ffi::c_double = -0.1f64;
    let mut be: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut omega0: ::core::ffi::c_double = 0.;
    let mut pomega0: ::core::ffi::c_double = 0.;
    let mut domega: ::core::ffi::c_double = 0.;
    let mut ei: ::core::ffi::c_double = 0.;
    let mut ej: ::core::ffi::c_double = 0.;
    let mut fm: ::core::ffi::c_double = 0.;
    let mut r#fn: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut vtmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut f: ::core::ffi::c_double = 0.;
    let mut f0: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut realomega_val: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut P: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut rho: *mut *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut *mut dcomplex>();
    let mut sigma: *mut *mut *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut *mut dcomplex>();
    let mut work_array: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut coe1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Omega: dcomplex = dcomplex { r: 0., i: 0. };
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    let mut kappa: dcomplex = dcomplex { r: 0., i: 0. };
    let mut kappa_p: dcomplex = dcomplex { r: 0., i: 0. };
    let mut mkappa_p: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut irr_list: *mut *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_int>();
    let mut irr_count: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    domega = (CGlobals::omega_max - CGlobals::omega_min)
        / (CGlobals::Ng - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    be = 1.0f64 / kB / (CGlobals::E_Temp / eV2Hartree);
    MPI_Comm_size(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut numprocs,
    );
    MPI_Comm_rank(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut myid,
    );
    kloop_s = myid * CGlobals::T_knum / numprocs;
    kloop_e =
        (myid + 1 as ::core::ffi::c_int) * CGlobals::T_knum / numprocs - 1 as ::core::ffi::c_int;
    time0 = 0.0f64;
    time1 = 0.0f64;
    time2 = 0.0f64;
    time3 = 0.0f64;
    irr_count = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul((pth + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21689: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_26957: {
                let fresh12 = &raw mut *irr_count.offset(p as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
                        .wrapping_mul((p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
                ) as *mut ::core::ffi::c_int;
            }
            p += 1;
        }
    }
    irr_list = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul((pth + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
    ) as *mut *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_21691: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_26871: {
                let fresh13 = &raw mut *irr_list.offset(p as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>()
                        as ::core::ffi::c_ulong)
                        .wrapping_mul((p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
                ) as *mut *mut *mut ::core::ffi::c_int;
                'port_c_scope_26873: {
                    m = 0 as ::core::ffi::c_int;
                    while m <= p {
                        'port_c_scope_26877: {
                            init_irreducible_components_pm(
                                p,
                                m,
                                (*irr_list.offset(p as isize)).offset(m as isize)
                                    as *mut *mut *mut ::core::ffi::c_int,
                                (*irr_count.offset(p as isize)).offset(m as isize)
                                    as *mut ::core::ffi::c_int,
                            );
                        }
                        m += 1;
                    }
                }
            }
            p += 1;
        }
    }
    work_array = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    rho = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((pth + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_21694: {
        p = 0 as ::core::ffi::c_int;
        while p < pth + 1 as ::core::ffi::c_int {
            'port_c_scope_26715: {
                let fresh14 = &raw mut *rho.offset(p as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as ::core::ffi::c_ulong)
                        .wrapping_mul((p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_26717: {
                    m = 0 as ::core::ffi::c_int;
                    while m < p + 1 as ::core::ffi::c_int {
                        'port_c_scope_26721: {
                            let fresh15 = &raw mut *(*rho.offset(p as isize)).offset(m as isize);
                            *fresh15 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as ::core::ffi::c_ulong)
                                    .wrapping_mul(
                                        *(*irr_count.offset(p as isize)).offset(m as isize)
                                            as ::core::ffi::c_ulong,
                                    ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_26723: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(m as isize) {
                                    'port_c_scope_26727: {
                                        let fresh16 = &raw mut *(*(*rho.offset(p as isize))
                                            .offset(m as isize))
                                        .offset(q as isize);
                                        *fresh16 = malloc(
                                            (::core::mem::size_of::<dcomplex>()
                                                as ::core::ffi::c_ulong)
                                                .wrapping_mul(
                                                    (CGlobals::MatDim * CGlobals::MatDim)
                                                        as ::core::ffi::c_ulong,
                                                ),
                                        )
                                            as *mut dcomplex;
                                    }
                                    q += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
            }
            p += 1;
        }
    }
    sigma = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut *mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(
                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong,
            ),
    ) as *mut *mut *mut *mut *mut *mut *mut dcomplex;
    'port_c_scope_21696: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_26395: {
                let fresh17 = &raw mut *sigma.offset(spin as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>()
                        as ::core::ffi::c_ulong)
                        .wrapping_mul(2 as ::core::ffi::c_ulong),
                ) as *mut *mut *mut *mut *mut *mut dcomplex;
                'port_c_scope_26397: {
                    eta_loop = 0 as ::core::ffi::c_int;
                    while eta_loop < 2 as ::core::ffi::c_int {
                        'port_c_scope_26401: {
                            let fresh18 =
                                &raw mut *(*sigma.offset(spin as isize)).offset(eta_loop as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>()
                                    as ::core::ffi::c_ulong)
                                    .wrapping_mul(CGlobals::Ng as ::core::ffi::c_ulong),
                            )
                                as *mut *mut *mut *mut *mut dcomplex;
                            'port_c_scope_26403: {
                                omg = 0 as ::core::ffi::c_int;
                                while omg < CGlobals::Ng {
                                    'port_c_scope_26407: {
                                        let fresh19 = &raw mut *(*(*sigma.offset(spin as isize))
                                            .offset(eta_loop as isize))
                                        .offset(omg as isize);
                                        *fresh19 = malloc(
                                            (::core::mem::size_of::<*mut *mut *mut dcomplex>()
                                                as ::core::ffi::c_ulong)
                                                .wrapping_mul(3 as ::core::ffi::c_ulong),
                                        )
                                            as *mut *mut *mut *mut dcomplex;
                                        'port_c_scope_26409: {
                                            xyz = 0 as ::core::ffi::c_int;
                                            while xyz < 3 as ::core::ffi::c_int {
                                                'port_c_scope_26413: {
                                                    let fresh20 = &raw mut *(*(*(*sigma
                                                        .offset(spin as isize))
                                                    .offset(eta_loop as isize))
                                                    .offset(omg as isize))
                                                    .offset(xyz as isize);
                                                    *fresh20 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                *mut *mut dcomplex,
                                                            >(
                                                            )
                                                                as ::core::ffi::c_ulong)
                                                                .wrapping_mul(
                                                                    (pth + 1 as ::core::ffi::c_int)
                                                                        as ::core::ffi::c_ulong,
                                                                ),
                                                        )
                                                            as *mut *mut *mut dcomplex;
                                                    'port_c_scope_26415: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < pth + 1 as ::core::ffi::c_int {
                                                            'port_c_scope_26419: {
                                                                let fresh21 =
                                                                    &raw mut *(*(*(*(*sigma
                                                                        .offset(spin as isize))
                                                                    .offset(eta_loop as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(xyz as isize))
                                                                    .offset(p as isize);
                                                                *fresh21 = malloc(
                                                                    (::core::mem::size_of::<*mut dcomplex>()
                                                                        as ::core::ffi::c_ulong)
                                                                        .wrapping_mul(
                                                                            (p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong,
                                                                        ),
                                                                ) as *mut *mut dcomplex;
                                                                'port_c_scope_26421: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < p + 1
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_26425: {
                                                                            let fresh22 = &raw mut *(*(*(*(*(*sigma
                                                                                .offset(spin as isize))
                                                                                .offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(xyz as isize))
                                                                                .offset(p as isize))
                                                                                .offset(m as isize);
                                                                            *fresh22 = malloc(
                                                                                (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
                                                                                    .wrapping_mul(
                                                                                        *(*irr_count.offset(p as isize)).offset(m as isize)
                                                                                            as ::core::ffi::c_ulong,
                                                                                    ),
                                                                            ) as *mut dcomplex;
                                                                            'port_c_scope_26427: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i
                                                                                    < *(*irr_count
                                                                                        .offset(
                                                                                        p as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        m as isize,
                                                                                    )
                                                                                {
                                                                                    'port_c_scope_26431: {
                                                                                        *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                            .offset(eta_loop as isize))
                                                                                            .offset(omg as isize))
                                                                                            .offset(xyz as isize))
                                                                                            .offset(p as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                xyz += 1;
                                            }
                                        }
                                    }
                                    omg += 1;
                                }
                            }
                        }
                        eta_loop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    Hk = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    Sk = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    WF = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::MatDim as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    P = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(3 as ::core::ffi::c_ulong),
    ) as *mut *mut dcomplex;
    'port_c_scope_21702: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26298: {
                let fresh23 = &raw mut *P.offset(i as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong).wrapping_mul(
                        (CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong,
                    ),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    realomega_val = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::Ng as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    ));
    CGlobals::Egap[0 as ::core::ffi::c_int as usize] = 1.0e+10f64;
    CGlobals::Egap[1 as ::core::ffi::c_int as usize] = 1.0e+10f64;
    domega = (CGlobals::omega_max - CGlobals::omega_min)
        / (CGlobals::Ng - 3 as ::core::ffi::c_int) as ::core::ffi::c_double;
    *realomega_val.offset(0 as ::core::ffi::c_int as isize) = CGlobals::omega_min;
    *realomega_val.offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::omega_min + 1.0f64 * domega / 3.0f64;
    *realomega_val.offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::omega_min + 2.0f64 * domega / 3.0f64;
    'port_c_scope_21712: {
        omg = 3 as ::core::ffi::c_int;
        while omg < CGlobals::Ng {
            'port_c_scope_26155: {
                omega0 = CGlobals::omega_min
                    + (omg - 2 as ::core::ffi::c_int) as ::core::ffi::c_double * domega;
                *realomega_val.offset(omg as isize) = omega0;
            }
            omg += 1;
        }
    }
    'port_c_scope_21713: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_23453: {
                'port_c_scope_23454: {
                    kloop = kloop_s;
                    while kloop <= kloop_e {
                        'port_c_scope_24338: {
                            if myid == Host_ID {
                                'port_c_scope_26109: {
                                    printf(
                                        b"For myid=0 and spin=%2d, kloop=%5d / %5d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        spin,
                                        kloop,
                                        kloop_e,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            dtime(&raw mut Stime);
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            'port_c_scope_24346: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::MatDim {
                                    'port_c_scope_25972: {
                                        x = (*eval.offset(i as isize) - CGlobals::ChemP) * be;
                                        if x <= -max_x {
                                            x = -max_x;
                                        }
                                        if max_x <= x {
                                            x = max_x;
                                        }
                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                        *eval.offset(i as isize) +=
                                            CGlobals::scissor * (1.0f64 - FermiF);
                                    }
                                    i += 1;
                                }
                            }
                            if *eval.offset(CGlobals::No[spin as usize] as isize)
                                - *eval.offset(
                                    (CGlobals::No[spin as usize] - 1 as ::core::ffi::c_int)
                                        as isize,
                                )
                                < CGlobals::Egap[spin as usize]
                            {
                                'port_c_scope_25908: {
                                    CGlobals::Egap[spin as usize] = *eval
                                        .offset(CGlobals::No[spin as usize] as isize)
                                        - *eval.offset(
                                            (CGlobals::No[spin as usize] - 1 as ::core::ffi::c_int)
                                                as isize,
                                        );
                                }
                            }
                            Calc_Momentum_Matrix(spin, k1, k2, k3, WF, eval, P);
                            dtime(&raw mut Etime);
                            time0 += Etime - Stime;
                            'port_c_scope_24351: {
                                eta_loop = 0 as ::core::ffi::c_int;
                                while eta_loop < 2 as ::core::ffi::c_int {
                                    'port_c_scope_24355: {
                                        eta = CGlobals::eta_val[eta_loop as usize];
                                        dtime(&raw mut Stime);
                                        'port_c_scope_24358: {
                                            omg = 0 as ::core::ffi::c_int;
                                            while omg < CGlobals::Ng {
                                                'port_c_scope_24376: {
                                                    omega0 = *realomega_val.offset(omg as isize);
                                                    'port_c_scope_24378: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim
                                                            * CGlobals::MatDim
                                                        {
                                                            'port_c_scope_25805: {
                                                                *(*(*(*rho.offset(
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
                                                                .offset(i as isize) =
                                                                    Complex(0.0f64, 0.0f64);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    'port_c_scope_24379: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_25707: {
                                                                x = (*eval.offset(i as isize)
                                                                    - CGlobals::ChemP)
                                                                    * be;
                                                                if x <= -max_x {
                                                                    x = -max_x;
                                                                }
                                                                if max_x <= x {
                                                                    x = max_x;
                                                                }
                                                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                                *(*(*(*rho.offset(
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
                                                                    (i * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) = Complex(FermiF, 0.0f64);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    'port_c_scope_24380: {
                                                        p = 1 as ::core::ffi::c_int;
                                                        while p <= pth {
                                                            'port_c_scope_24875: {
                                                                if p == 1 as ::core::ffi::c_int {
                                                                    'port_c_scope_25669: {
                                                                        ms =
                                                                            0 as ::core::ffi::c_int;
                                                                        me = p;
                                                                    }
                                                                } else if p
                                                                    == 2 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_25672: {
                                                                        ms =
                                                                            1 as ::core::ffi::c_int;
                                                                        me =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                                'port_c_scope_24877: {
                                                                    mm = ms;
                                                                    while mm <= me {
                                                                        'port_c_scope_24881: {
                                                                            Omega.r = (2 as ::core::ffi::c_int * mm - p)
                                                                                as ::core::ffi::c_double * omega0;
                                                                            Omega.i = eta;
                                                                            'port_c_scope_24884: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q
                                                                                    < *(*irr_count
                                                                                        .offset(
                                                                                        p as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        mm as isize,
                                                                                    )
                                                                                {
                                                                                    'port_c_scope_24888: {
                                                                                        Nxyz[0 as ::core::ffi::c_int as usize] = 0
                                                                                            as ::core::ffi::c_int;
                                                                                        Nxyz[1 as ::core::ffi::c_int as usize] = 0
                                                                                            as ::core::ffi::c_int;
                                                                                        Nxyz[2 as ::core::ffi::c_int as usize] = 0
                                                                                            as ::core::ffi::c_int;
                                                                                        Nxyz[3 as ::core::ffi::c_int as usize] = 0
                                                                                            as ::core::ffi::c_int;
                                                                                        Nxyz[4 as ::core::ffi::c_int as usize] = 0
                                                                                            as ::core::ffi::c_int;
                                                                                        Nxyz[5 as ::core::ffi::c_int as usize] = 0
                                                                                            as ::core::ffi::c_int;
                                                                                        'port_c_scope_24895: {
                                                                                            i = 0 as ::core::ffi::c_int;
                                                                                            while i
                                                                                                < p
                                                                                            {
                                                                                                'port_c_scope_25549: {
                                                                                                    xyz = *(*(*(*irr_list.offset(p as isize))
                                                                                                        .offset(mm as isize))
                                                                                                        .offset(q as isize))
                                                                                                        .offset(i as isize);
                                                                                                    Nxyz[xyz as usize] += 1;
                                                                                                }
                                                                                                i += 1;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_24896: {
                                                                                            i = 0 as ::core::ffi::c_int;
                                                                                            while i < CGlobals::MatDim * CGlobals::MatDim {
                                                                                                'port_c_scope_25522: {
                                                                                                    *work_array.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                                                                }
                                                                                                i += 1;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_24897: {
                                                                                            xyz = 0 as ::core::ffi::c_int;
                                                                                            while xyz < 3 as ::core::ffi::c_int {
                                                                                                'port_c_scope_25081: {
                                                                                                    l0 = remove_one_and_get_pmq(
                                                                                                        p,
                                                                                                        mm,
                                                                                                        q,
                                                                                                        xyz,
                                                                                                        &raw mut p02,
                                                                                                        &raw mut m02,
                                                                                                        &raw mut q02,
                                                                                                    );
                                                                                                    l1 = remove_one_and_get_pmq(
                                                                                                        p,
                                                                                                        mm,
                                                                                                        q,
                                                                                                        3 as ::core::ffi::c_int + xyz,
                                                                                                        &raw mut p12,
                                                                                                        &raw mut m12,
                                                                                                        &raw mut q12,
                                                                                                    );
                                                                                                    if l0 == 1 as ::core::ffi::c_int {
                                                                                                        'port_c_scope_25287: {
                                                                                                            alphai = Nxyz[xyz as usize] as ::core::ffi::c_double
                                                                                                                / p as ::core::ffi::c_double;
                                                                                                            alpha = Complex(alphai, 0.0f64);
                                                                                                            beta = Complex(1.0f64, 0.0f64);
                                                                                                            m = CGlobals::MatDim;
                                                                                                            n = CGlobals::MatDim;
                                                                                                            k = CGlobals::MatDim;
                                                                                                            zgemm_(
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                &raw mut m,
                                                                                                                &raw mut n,
                                                                                                                &raw mut k,
                                                                                                                &raw mut alpha,
                                                                                                                *P.offset(xyz as isize),
                                                                                                                &raw mut m,
                                                                                                                *(*(*rho.offset(p02 as isize)).offset(m02 as isize))
                                                                                                                    .offset(q02 as isize),
                                                                                                                &raw mut k,
                                                                                                                &raw mut beta,
                                                                                                                work_array,
                                                                                                                &raw mut m,
                                                                                                            );
                                                                                                            alpha = Complex(-alphai, 0.0f64);
                                                                                                            beta = Complex(1.0f64, 0.0f64);
                                                                                                            m = CGlobals::MatDim;
                                                                                                            n = CGlobals::MatDim;
                                                                                                            k = CGlobals::MatDim;
                                                                                                            zgemm_(
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                &raw mut m,
                                                                                                                &raw mut n,
                                                                                                                &raw mut k,
                                                                                                                &raw mut alpha,
                                                                                                                *(*(*rho.offset(p02 as isize)).offset(m02 as isize))
                                                                                                                    .offset(q02 as isize),
                                                                                                                &raw mut m,
                                                                                                                *P.offset(xyz as isize),
                                                                                                                &raw mut k,
                                                                                                                &raw mut beta,
                                                                                                                work_array,
                                                                                                                &raw mut m,
                                                                                                            );
                                                                                                        }
                                                                                                    }
                                                                                                    if l1 == 1 as ::core::ffi::c_int {
                                                                                                        'port_c_scope_25087: {
                                                                                                            betai = Nxyz[(3 as ::core::ffi::c_int + xyz) as usize]
                                                                                                                as ::core::ffi::c_double / p as ::core::ffi::c_double;
                                                                                                            alpha = Complex(-betai, 0.0f64);
                                                                                                            beta = Complex(1.0f64, 0.0f64);
                                                                                                            m = CGlobals::MatDim;
                                                                                                            n = CGlobals::MatDim;
                                                                                                            k = CGlobals::MatDim;
                                                                                                            zgemm_(
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                &raw mut m,
                                                                                                                &raw mut n,
                                                                                                                &raw mut k,
                                                                                                                &raw mut alpha,
                                                                                                                *P.offset(xyz as isize),
                                                                                                                &raw mut m,
                                                                                                                *(*(*rho.offset(p12 as isize)).offset(m12 as isize))
                                                                                                                    .offset(q12 as isize),
                                                                                                                &raw mut k,
                                                                                                                &raw mut beta,
                                                                                                                work_array,
                                                                                                                &raw mut m,
                                                                                                            );
                                                                                                            alpha = Complex(betai, 0.0f64);
                                                                                                            beta = Complex(1.0f64, 0.0f64);
                                                                                                            m = CGlobals::MatDim;
                                                                                                            n = CGlobals::MatDim;
                                                                                                            k = CGlobals::MatDim;
                                                                                                            zgemm_(
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                                    as *mut ::core::ffi::c_char,
                                                                                                                &raw mut m,
                                                                                                                &raw mut n,
                                                                                                                &raw mut k,
                                                                                                                &raw mut alpha,
                                                                                                                *(*(*rho.offset(p12 as isize)).offset(m12 as isize))
                                                                                                                    .offset(q12 as isize),
                                                                                                                &raw mut m,
                                                                                                                *P.offset(xyz as isize),
                                                                                                                &raw mut k,
                                                                                                                &raw mut beta,
                                                                                                                work_array,
                                                                                                                &raw mut m,
                                                                                                            );
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                xyz += 1;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_24898: {
                                                                                            i = 0 as ::core::ffi::c_int;
                                                                                            while i < CGlobals::MatDim {
                                                                                                'port_c_scope_24902: {
                                                                                                    ei = *eval.offset(i as isize);
                                                                                                    'port_c_scope_24904: {
                                                                                                        j = 0 as ::core::ffi::c_int;
                                                                                                        while j < CGlobals::MatDim {
                                                                                                            'port_c_scope_24908: {
                                                                                                                ej = *eval.offset(j as isize);
                                                                                                                ctmp1.r = Omega.r - (ei - ej);
                                                                                                                ctmp1.i = Omega.i;
                                                                                                                ctmp2 = Complex(1.0f64, 0.0f64);
                                                                                                                ctmp3 = Cdiv(ctmp2, ctmp1);
                                                                                                                ctmp1 = *work_array.offset((j * CGlobals::MatDim + i) as isize);
                                                                                                                *(*(*(*rho.offset(p as isize)).offset(mm as isize))
                                                                                                                    .offset(q as isize))
                                                                                                                    .offset((j * CGlobals::MatDim + i) as isize) = Cmul(ctmp1, ctmp3);
                                                                                                                if fabs(ei - ej) < dEcut {
                                                                                                                    'port_c_scope_24918: {
                                                                                                                        *(*(*(*rho.offset(p as isize)).offset(mm as isize))
                                                                                                                            .offset(q as isize))
                                                                                                                            .offset((j * CGlobals::MatDim + i) as isize) = Complex(
                                                                                                                            0.0f64,
                                                                                                                            0.0f64,
                                                                                                                        );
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
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        mm += 1;
                                                                    }
                                                                }
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                    'port_c_scope_24381: {
                                                        p = 1 as ::core::ffi::c_int;
                                                        while p <= pth {
                                                            'port_c_scope_24385: {
                                                                if p == 1 as ::core::ffi::c_int {
                                                                    'port_c_scope_24837: {
                                                                        ms =
                                                                            0 as ::core::ffi::c_int;
                                                                        me = p;
                                                                    }
                                                                } else if p
                                                                    == 2 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_24840: {
                                                                        ms =
                                                                            1 as ::core::ffi::c_int;
                                                                        me =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                                'port_c_scope_24387: {
                                                                    mm = ms;
                                                                    while mm <= me {
                                                                        'port_c_scope_24391: {
                                                                            'port_c_scope_24392: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q
                                                                                    < *(*irr_count
                                                                                        .offset(
                                                                                        p as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        mm as isize,
                                                                                    )
                                                                                {
                                                                                    'port_c_scope_24396: {
                                                                                        csum[0 as ::core::ffi::c_int as usize] = Complex(
                                                                                            0.0f64,
                                                                                            0.0f64,
                                                                                        );
                                                                                        csum[1 as ::core::ffi::c_int as usize] = Complex(
                                                                                            0.0f64,
                                                                                            0.0f64,
                                                                                        );
                                                                                        csum[2 as ::core::ffi::c_int as usize] = Complex(
                                                                                            0.0f64,
                                                                                            0.0f64,
                                                                                        );
                                                                                        'port_c_scope_24400: {
                                                                                            i = 0 as ::core::ffi::c_int;
                                                                                            while i < 3 as ::core::ffi::c_int {
                                                                                                'port_c_scope_24650: {
                                                                                                    'port_c_scope_24651: {
                                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                                        while m < CGlobals::MatDim {
                                                                                                            'port_c_scope_24655: {
                                                                                                                'port_c_scope_24656: {
                                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                                    while n < CGlobals::MatDim {
                                                                                                                        'port_c_scope_24660: {
                                                                                                                            ctmp1 = *(*P.offset(i as isize))
                                                                                                                                .offset((m * CGlobals::MatDim + n) as isize);
                                                                                                                            ctmp2 = *(*(*(*rho.offset(p as isize)).offset(mm as isize))
                                                                                                                                .offset(q as isize))
                                                                                                                                .offset((m * CGlobals::MatDim + n) as isize);
                                                                                                                            csum[i as usize].r += ctmp1.r * ctmp2.r + ctmp1.i * ctmp2.i;
                                                                                                                            csum[i as usize].i += ctmp1.r * ctmp2.i - ctmp1.i * ctmp2.r;
                                                                                                                        }
                                                                                                                        n += 1;
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            m += 1;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                i += 1;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_24401: {
                                                                                            i = 0 as ::core::ffi::c_int;
                                                                                            while i < 3 as ::core::ffi::c_int {
                                                                                                'port_c_scope_24608: {
                                                                                                    csum[i as usize].r
                                                                                                        *= *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                                                    csum[i as usize].i
                                                                                                        *= *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                                                }
                                                                                                i += 1;
                                                                                            }
                                                                                        }
                                                                                        *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                            .offset(eta_loop as isize))
                                                                                            .offset(omg as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(p as isize))
                                                                                            .offset(mm as isize))
                                                                                            .offset(q as isize) = Cadd(
                                                                                            *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                                .offset(eta_loop as isize))
                                                                                                .offset(omg as isize))
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(p as isize))
                                                                                                .offset(mm as isize))
                                                                                                .offset(q as isize),
                                                                                            csum[0 as ::core::ffi::c_int as usize],
                                                                                        );
                                                                                        *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                            .offset(eta_loop as isize))
                                                                                            .offset(omg as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(p as isize))
                                                                                            .offset(mm as isize))
                                                                                            .offset(q as isize) = Cadd(
                                                                                            *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                                .offset(eta_loop as isize))
                                                                                                .offset(omg as isize))
                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                .offset(p as isize))
                                                                                                .offset(mm as isize))
                                                                                                .offset(q as isize),
                                                                                            csum[1 as ::core::ffi::c_int as usize],
                                                                                        );
                                                                                        *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                            .offset(eta_loop as isize))
                                                                                            .offset(omg as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(p as isize))
                                                                                            .offset(mm as isize))
                                                                                            .offset(q as isize) = Cadd(
                                                                                            *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                                .offset(eta_loop as isize))
                                                                                                .offset(omg as isize))
                                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                                .offset(p as isize))
                                                                                                .offset(mm as isize))
                                                                                                .offset(q as isize),
                                                                                            csum[2 as ::core::ffi::c_int as usize],
                                                                                        );
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        mm += 1;
                                                                    }
                                                                }
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                omg += 1;
                                            }
                                        }
                                        dtime(&raw mut Etime);
                                        time2 += Etime - Stime;
                                    }
                                    eta_loop += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                'port_c_scope_23455: {
                    eta_loop = 0 as ::core::ffi::c_int;
                    while eta_loop < 2 as ::core::ffi::c_int {
                        'port_c_scope_23967: {
                            'port_c_scope_23968: {
                                omg = 0 as ::core::ffi::c_int;
                                while omg < CGlobals::Ng {
                                    'port_c_scope_23972: {
                                        omega0 = *realomega_val.offset(omg as isize);
                                        kappa = Complex(0.0f64, -1.0f64 / omega0);
                                        kappa_p = Complex(1.0f64, 0.0f64);
                                        f = 1.0f64 / (CGlobals::tweight * Cell_Volume);
                                        'port_c_scope_23977: {
                                            p = 1 as ::core::ffi::c_int;
                                            while p <= pth {
                                                'port_c_scope_23981: {
                                                    kappa_p = Cmul(kappa, kappa_p);
                                                    mkappa_p.r = -kappa_p.r * f;
                                                    mkappa_p.i = -kappa_p.i * f;
                                                    if p == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_24216: {
                                                            ms = 0 as ::core::ffi::c_int;
                                                            me = p;
                                                        }
                                                    } else if p == 2 as ::core::ffi::c_int {
                                                        'port_c_scope_24219: {
                                                            ms = 1 as ::core::ffi::c_int;
                                                            me = 1 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                    'port_c_scope_23986: {
                                                        mm = ms;
                                                        while mm <= me {
                                                            'port_c_scope_23990: {
                                                                'port_c_scope_23991: {
                                                                    q = 0 as ::core::ffi::c_int;
                                                                    while q < *(*irr_count
                                                                        .offset(p as isize))
                                                                    .offset(mm as isize)
                                                                    {
                                                                        'port_c_scope_23995: {
                                                                            *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                .offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(p as isize))
                                                                                .offset(mm as isize))
                                                                                .offset(q as isize) = Cmul(
                                                                                *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                    .offset(eta_loop as isize))
                                                                                    .offset(omg as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(mm as isize))
                                                                                    .offset(q as isize),
                                                                                mkappa_p,
                                                                            );
                                                                            *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                .offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(p as isize))
                                                                                .offset(mm as isize))
                                                                                .offset(q as isize) = Cmul(
                                                                                *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                    .offset(eta_loop as isize))
                                                                                    .offset(omg as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(mm as isize))
                                                                                    .offset(q as isize),
                                                                                mkappa_p,
                                                                            );
                                                                            *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                .offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(p as isize))
                                                                                .offset(mm as isize))
                                                                                .offset(q as isize) = Cmul(
                                                                                *(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                    .offset(eta_loop as isize))
                                                                                    .offset(omg as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(mm as isize))
                                                                                    .offset(q as isize),
                                                                                mkappa_p,
                                                                            );
                                                                        }
                                                                        q += 1;
                                                                    }
                                                                }
                                                            }
                                                            mm += 1;
                                                        }
                                                    }
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    omg += 1;
                                }
                            }
                        }
                        eta_loop += 1;
                    }
                }
                p = 2 as ::core::ffi::c_int;
                mm = 1 as ::core::ffi::c_int;
                eta_loop = 0 as ::core::ffi::c_int;
                let mut A: *mut ::core::ffi::c_double =
                    ::core::ptr::null_mut::<::core::ffi::c_double>();
                let mut w: [::core::ffi::c_double; 4] = [0.; 4];
                let mut b: [dcomplex; 4] = [dcomplex { r: 0., i: 0. }; 4];
                let mut c: [dcomplex; 4] = [dcomplex { r: 0., i: 0. }; 4];
                A = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
                        .wrapping_mul(16 as ::core::ffi::c_ulong),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_23462: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 4 as ::core::ffi::c_int {
                        w[i as usize] = *realomega_val.offset(i as isize);
                        i += 1;
                    }
                }
                'port_c_scope_23463: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 4 as ::core::ffi::c_int {
                        'port_c_scope_23877: {
                            'port_c_scope_23878: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 4 as ::core::ffi::c_int {
                                    'port_c_scope_23882: {
                                        *A.offset((j * 4 as ::core::ffi::c_int + i) as isize) =
                                            pow(w[i as usize], j as ::core::ffi::c_double);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Calc_Inverse(4 as ::core::ffi::c_int, A);
                'port_c_scope_23465: {
                    xyz = 0 as ::core::ffi::c_int;
                    while xyz < 3 as ::core::ffi::c_int {
                        'port_c_scope_23477: {
                            'port_c_scope_23478: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(mm as isize) {
                                    'port_c_scope_23482: {
                                        'port_c_scope_23483: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 4 as ::core::ffi::c_int {
                                                'port_c_scope_23729: {
                                                    b[i as usize].r = (*(*(*(*(*(*(*sigma
                                                        .offset(spin as isize))
                                                    .offset(eta_loop as isize))
                                                    .offset(i as isize))
                                                    .offset(xyz as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .r * w[i as usize]
                                                        * w[i as usize];
                                                    b[i as usize].i = (*(*(*(*(*(*(*sigma
                                                        .offset(spin as isize))
                                                    .offset(eta_loop as isize))
                                                    .offset(i as isize))
                                                    .offset(xyz as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .i * w[i as usize]
                                                        * w[i as usize];
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_23484: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 4 as ::core::ffi::c_int {
                                                'port_c_scope_23638: {
                                                    c[i as usize] = Complex(0.0f64, 0.0f64);
                                                    'port_c_scope_23640: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < 4 as ::core::ffi::c_int {
                                                            'port_c_scope_23644: {
                                                                c[i as usize].r += *A.offset(
                                                                    (j * 4 as ::core::ffi::c_int
                                                                        + i)
                                                                        as isize,
                                                                ) * b
                                                                    [j as usize]
                                                                    .r;
                                                                c[i as usize].i += *A.offset(
                                                                    (j * 4 as ::core::ffi::c_int
                                                                        + i)
                                                                        as isize,
                                                                ) * b
                                                                    [j as usize]
                                                                    .i;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_23485: {
                                            omg = 0 as ::core::ffi::c_int;
                                            while omg < CGlobals::Ng {
                                                'port_c_scope_23489: {
                                                    omega0 = *realomega_val.offset(omg as isize);
                                                    (*(*(*(*(*(*(*sigma
                                                        .offset(spin as isize))
                                                    .offset(eta_loop as isize))
                                                    .offset(omg as isize))
                                                    .offset(xyz as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .r -= c[0 as ::core::ffi::c_int as usize].r
                                                        / (omega0 * omega0)
                                                        + c[1 as ::core::ffi::c_int as usize].r
                                                            / omega0
                                                        + c[2 as ::core::ffi::c_int as usize].r;
                                                    (*(*(*(*(*(*(*sigma
                                                        .offset(spin as isize))
                                                    .offset(eta_loop as isize))
                                                    .offset(omg as isize))
                                                    .offset(xyz as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .i -= c[0 as ::core::ffi::c_int as usize].i
                                                        / (omega0 * omega0)
                                                        + c[1 as ::core::ffi::c_int as usize].i
                                                            / omega0
                                                        + c[2 as ::core::ffi::c_int as usize].i;
                                                }
                                                omg += 1;
                                            }
                                        }
                                    }
                                    q += 1;
                                }
                            }
                        }
                        xyz += 1;
                    }
                }
                free(A as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    dtime(&raw mut Stime);
    'port_c_scope_21715: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_23398: {
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (&raw mut CGlobals::Egap as *mut ::core::ffi::c_double).offset(spin as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                    &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
                );
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        CGlobals::Egap[1 as ::core::ffi::c_int as usize] =
            CGlobals::Egap[0 as ::core::ffi::c_int as usize];
    }
    'port_c_scope_21717: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_23071: {
                'port_c_scope_23072: {
                    eta_loop = 0 as ::core::ffi::c_int;
                    while eta_loop < 2 as ::core::ffi::c_int {
                        'port_c_scope_23076: {
                            'port_c_scope_23077: {
                                omg = 0 as ::core::ffi::c_int;
                                while omg < CGlobals::Ng {
                                    'port_c_scope_23081: {
                                        'port_c_scope_23082: {
                                            p = 1 as ::core::ffi::c_int;
                                            while p <= pth {
                                                'port_c_scope_23086: {
                                                    if p == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_23322: {
                                                            ms = 0 as ::core::ffi::c_int;
                                                            me = p;
                                                        }
                                                    } else if p == 2 as ::core::ffi::c_int {
                                                        'port_c_scope_23325: {
                                                            ms = 1 as ::core::ffi::c_int;
                                                            me = 1 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                    'port_c_scope_23088: {
                                                        mm = ms;
                                                        while mm <= me {
                                                            'port_c_scope_23092: {
                                                                MPI_Allreduce(
                                                                    MPI_IN_PLACE,
                                                                    (*(*(*(*(*(*sigma
                                                                        .offset(spin as isize))
                                                                    .offset(eta_loop as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as *mut dcomplex
                                                                        as *mut ::core::ffi::c_void,
                                                                    2 as ::core::ffi::c_int
                                                                        * *(*irr_count
                                                                            .offset(p as isize))
                                                                        .offset(mm as isize),
                                                                    &raw mut CGlobals::ompi_mpi_double
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Datatype,
                                                                    &raw mut CGlobals::ompi_mpi_op_sum
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Op,
                                                                    &raw mut CGlobals::ompi_mpi_comm_world
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Comm,
                                                                );
                                                                MPI_Allreduce(
                                                                    MPI_IN_PLACE,
                                                                    (*(*(*(*(*(*sigma
                                                                        .offset(spin as isize))
                                                                    .offset(eta_loop as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as *mut dcomplex
                                                                        as *mut ::core::ffi::c_void,
                                                                    2 as ::core::ffi::c_int
                                                                        * *(*irr_count
                                                                            .offset(p as isize))
                                                                        .offset(mm as isize),
                                                                    &raw mut CGlobals::ompi_mpi_double
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Datatype,
                                                                    &raw mut CGlobals::ompi_mpi_op_sum
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Op,
                                                                    &raw mut CGlobals::ompi_mpi_comm_world
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Comm,
                                                                );
                                                                MPI_Allreduce(
                                                                    MPI_IN_PLACE,
                                                                    (*(*(*(*(*(*sigma
                                                                        .offset(spin as isize))
                                                                    .offset(eta_loop as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as *mut dcomplex
                                                                        as *mut ::core::ffi::c_void,
                                                                    2 as ::core::ffi::c_int
                                                                        * *(*irr_count
                                                                            .offset(p as isize))
                                                                        .offset(mm as isize),
                                                                    &raw mut CGlobals::ompi_mpi_double
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Datatype,
                                                                    &raw mut CGlobals::ompi_mpi_op_sum
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Op,
                                                                    &raw mut CGlobals::ompi_mpi_comm_world
                                                                        as *mut ::core::ffi::c_void
                                                                        as MPI_Comm,
                                                                );
                                                            }
                                                            mm += 1;
                                                        }
                                                    }
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    omg += 1;
                                }
                            }
                        }
                        eta_loop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    dtime(&raw mut Etime);
    time3 += Etime - Stime;
    'port_c_scope_21720: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_22315: {
                'port_c_scope_22316: {
                    p = 1 as ::core::ffi::c_int;
                    while p <= pth {
                        'port_c_scope_22320: {
                            if p == 1 as ::core::ffi::c_int {
                                'port_c_scope_22996: {
                                    ms = 0 as ::core::ffi::c_int;
                                    me = p;
                                }
                            } else if p == 2 as ::core::ffi::c_int {
                                'port_c_scope_22999: {
                                    ms = 1 as ::core::ffi::c_int;
                                    me = 1 as ::core::ffi::c_int;
                                }
                            }
                            'port_c_scope_22322: {
                                mm = ms;
                                while mm <= me {
                                    'port_c_scope_22326: {
                                        'port_c_scope_22327: {
                                            q = 0 as ::core::ffi::c_int;
                                            while q < *(*irr_count.offset(p as isize))
                                                .offset(mm as isize)
                                            {
                                                'port_c_scope_22331: {
                                                    'port_c_scope_22332: {
                                                        omg = 0 as ::core::ffi::c_int;
                                                        while omg < CGlobals::Ng {
                                                            'port_c_scope_22336: {
                                                                omega0 = *realomega_val
                                                                    .offset(omg as isize);
                                                                x0 = CGlobals::Egap[spin as usize]
                                                                    - 1.0e-5f64;
                                                                f1 = 0.5f64
                                                                    * (erf(
                                                                        1.0e+5f64 * (omega0 - x0)
                                                                    ) + 1.0f64);
                                                                f0 = 1.0f64 - f1;
                                                                (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize))
                                                                    .r = f0
                                                                    * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(omg as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(p as isize))
                                                                        .offset(mm as isize))
                                                                        .offset(q as isize))
                                                                        .r
                                                                    + f1
                                                                        * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(p as isize))
                                                                            .offset(mm as isize))
                                                                            .offset(q as isize))
                                                                            .r;
                                                                (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize))
                                                                    .r = f0
                                                                    * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(omg as isize))
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(p as isize))
                                                                        .offset(mm as isize))
                                                                        .offset(q as isize))
                                                                        .r
                                                                    + f1
                                                                        * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(p as isize))
                                                                            .offset(mm as isize))
                                                                            .offset(q as isize))
                                                                            .r;
                                                                (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize))
                                                                    .r = f0
                                                                    * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(omg as isize))
                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(p as isize))
                                                                        .offset(mm as isize))
                                                                        .offset(q as isize))
                                                                        .r
                                                                    + f1
                                                                        * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(p as isize))
                                                                            .offset(mm as isize))
                                                                            .offset(q as isize))
                                                                            .r;
                                                                (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize))
                                                                    .i = f0
                                                                    * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(omg as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(p as isize))
                                                                        .offset(mm as isize))
                                                                        .offset(q as isize))
                                                                        .i
                                                                    + f1
                                                                        * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(p as isize))
                                                                            .offset(mm as isize))
                                                                            .offset(q as isize))
                                                                            .i;
                                                                (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize))
                                                                    .i = f0
                                                                    * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(omg as isize))
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(p as isize))
                                                                        .offset(mm as isize))
                                                                        .offset(q as isize))
                                                                        .i
                                                                    + f1
                                                                        * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(p as isize))
                                                                            .offset(mm as isize))
                                                                            .offset(q as isize))
                                                                            .i;
                                                                (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize))
                                                                    .i = f0
                                                                    * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(omg as isize))
                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(p as isize))
                                                                        .offset(mm as isize))
                                                                        .offset(q as isize))
                                                                        .i
                                                                    + f1
                                                                        * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(p as isize))
                                                                            .offset(mm as isize))
                                                                            .offset(q as isize))
                                                                            .i;
                                                            }
                                                            omg += 1;
                                                        }
                                                    }
                                                }
                                                q += 1;
                                            }
                                        }
                                    }
                                    mm += 1;
                                }
                            }
                        }
                        p += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_22292: {
            save_dc_col(fname, CGlobals::Ng, sigma, irr_count, realomega_val);
        }
    }
    if measure_time != 0 {
        'port_c_scope_22266: {
            printf(
                b"myid=%2d time: %10.6f %10.6f %10.6f %10.6f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                time0,
                time1,
                time2,
                time3,
            );
        }
    }
    free(work_array as *mut ::core::ffi::c_void);
    'port_c_scope_21724: {
        p = 0 as ::core::ffi::c_int;
        while p < pth + 1 as ::core::ffi::c_int {
            'port_c_scope_22164: {
                'port_c_scope_22165: {
                    m = 0 as ::core::ffi::c_int;
                    while m < p + 1 as ::core::ffi::c_int {
                        'port_c_scope_22180: {
                            'port_c_scope_22181: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(m as isize) {
                                    'port_c_scope_22200: {
                                        free(
                                            *(*(*rho.offset(p as isize)).offset(m as isize))
                                                .offset(q as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    q += 1;
                                }
                            }
                            free(*(*rho.offset(p as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        m += 1;
                    }
                }
                free(*rho.offset(p as isize) as *mut ::core::ffi::c_void);
            }
            p += 1;
        }
    }
    free(rho as *mut ::core::ffi::c_void);
    'port_c_scope_21726: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_21946: {
                'port_c_scope_21947: {
                    eta_loop = 0 as ::core::ffi::c_int;
                    while eta_loop < 2 as ::core::ffi::c_int {
                        'port_c_scope_21963: {
                            'port_c_scope_21964: {
                                omg = 0 as ::core::ffi::c_int;
                                while omg < CGlobals::Ng {
                                    'port_c_scope_21984: {
                                        'port_c_scope_21985: {
                                            xyz = 0 as ::core::ffi::c_int;
                                            while xyz < 3 as ::core::ffi::c_int {
                                                'port_c_scope_22009: {
                                                    'port_c_scope_22010: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < pth + 1 as ::core::ffi::c_int {
                                                            'port_c_scope_22038: {
                                                                'port_c_scope_22039: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < p + 1
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_22070: {
                                                                            free(
                                                                                *(*(*(*(*(*sigma.offset(spin as isize))
                                                                                    .offset(eta_loop as isize))
                                                                                    .offset(omg as isize))
                                                                                    .offset(xyz as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*(*(*sigma
                                                                        .offset(spin as isize))
                                                                    .offset(eta_loop as isize))
                                                                    .offset(omg as isize))
                                                                    .offset(xyz as isize))
                                                                    .offset(p as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*sigma.offset(spin as isize))
                                                            .offset(eta_loop as isize))
                                                        .offset(omg as isize))
                                                        .offset(xyz as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                xyz += 1;
                                            }
                                        }
                                        free(
                                            *(*(*sigma.offset(spin as isize))
                                                .offset(eta_loop as isize))
                                            .offset(omg as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    omg += 1;
                                }
                            }
                            free(*(*sigma.offset(spin as isize)).offset(eta_loop as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        eta_loop += 1;
                    }
                }
                free(*sigma.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(sigma as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    'port_c_scope_21732: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21888: {
                free(*P.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(P as *mut ::core::ffi::c_void);
    free(realomega_val as *mut ::core::ffi::c_void);
    'port_c_scope_21735: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_21781: {
                'port_c_scope_21782: {
                    m = 0 as ::core::ffi::c_int;
                    while m <= p {
                        'port_c_scope_21797: {
                            'port_c_scope_21798: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(m as isize) {
                                    'port_c_scope_21818: {
                                        free(
                                            *(*(*irr_list.offset(p as isize)).offset(m as isize))
                                                .offset(q as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    q += 1;
                                }
                            }
                            free(*(*irr_list.offset(p as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        m += 1;
                    }
                }
                free(*irr_list.offset(p as isize) as *mut ::core::ffi::c_void);
            }
            p += 1;
        }
    }
    free(irr_list as *mut ::core::ffi::c_void);
    'port_c_scope_21737: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_21749: {
                free(*irr_count.offset(p as isize) as *mut ::core::ffi::c_void);
            }
            p += 1;
        }
    }
    free(irr_count as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn DC_noncol(
    mut pth: ::core::ffi::c_int,
    mut fname: *mut ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut ms: ::core::ffi::c_int = 0;
    let mut me: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Ii: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut xyz: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kloop_s: ::core::ffi::c_int = 0;
    let mut kloop_e: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut omg: ::core::ffi::c_int = 0;
    let mut Nxyz: [::core::ffi::c_int; 6] = [0; 6];
    let mut eta_loop: ::core::ffi::c_int = 0;
    let mut mm: ::core::ffi::c_int = 0;
    let mut p02: ::core::ffi::c_int = 0;
    let mut m02: ::core::ffi::c_int = 0;
    let mut q02: ::core::ffi::c_int = 0;
    let mut p12: ::core::ffi::c_int = 0;
    let mut m12: ::core::ffi::c_int = 0;
    let mut q12: ::core::ffi::c_int = 0;
    let mut l0: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eta: ::core::ffi::c_double = 0.;
    let mut Bi: ::core::ffi::c_double = 0.;
    let mut alphai: ::core::ffi::c_double = 0.;
    let mut betai: ::core::ffi::c_double = 0.;
    let mut dEcut: ::core::ffi::c_double = -0.1f64;
    let mut be: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut omega0: ::core::ffi::c_double = 0.;
    let mut pomega0: ::core::ffi::c_double = 0.;
    let mut domega: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut fm: ::core::ffi::c_double = 0.;
    let mut r#fn: ::core::ffi::c_double = 0.;
    let mut f0: ::core::ffi::c_double = 0.;
    let mut f1: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut vtmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut f: ::core::ffi::c_double = 0.;
    let mut realomega_val: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut P: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut rho: *mut *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut *mut dcomplex>();
    let mut sigma: *mut *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
    let mut work_array: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut coe1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Omega: dcomplex = dcomplex { r: 0., i: 0. };
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    let mut kappa: dcomplex = dcomplex { r: 0., i: 0. };
    let mut kappa_p: dcomplex = dcomplex { r: 0., i: 0. };
    let mut mkappa_p: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut irr_list: *mut *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_int>();
    let mut irr_count: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    domega = (CGlobals::omega_max - CGlobals::omega_min)
        / (CGlobals::Ng - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    be = 1.0f64 / kB / (CGlobals::E_Temp / eV2Hartree);
    MPI_Comm_size(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut numprocs,
    );
    MPI_Comm_rank(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut myid,
    );
    kloop_s = myid * CGlobals::T_knum / numprocs;
    kloop_e =
        (myid + 1 as ::core::ffi::c_int) * CGlobals::T_knum / numprocs - 1 as ::core::ffi::c_int;
    time0 = 0.0f64;
    time1 = 0.0f64;
    time2 = 0.0f64;
    time3 = 0.0f64;
    irr_count = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul((pth + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_27136: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_32027: {
                let fresh24 = &raw mut *irr_count.offset(p as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
                        .wrapping_mul((p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
                ) as *mut ::core::ffi::c_int;
            }
            p += 1;
        }
    }
    irr_list = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul((pth + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
    ) as *mut *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_27138: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_31941: {
                let fresh25 = &raw mut *irr_list.offset(p as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>()
                        as ::core::ffi::c_ulong)
                        .wrapping_mul((p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
                ) as *mut *mut *mut ::core::ffi::c_int;
                'port_c_scope_31943: {
                    m = 0 as ::core::ffi::c_int;
                    while m <= p {
                        'port_c_scope_31947: {
                            init_irreducible_components_pm(
                                p,
                                m,
                                (*irr_list.offset(p as isize)).offset(m as isize)
                                    as *mut *mut *mut ::core::ffi::c_int,
                                (*irr_count.offset(p as isize)).offset(m as isize)
                                    as *mut ::core::ffi::c_int,
                            );
                        }
                        m += 1;
                    }
                }
            }
            p += 1;
        }
    }
    work_array = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim2 * CGlobals::MatDim2) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    rho = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((pth + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_27141: {
        p = 0 as ::core::ffi::c_int;
        while p < pth + 1 as ::core::ffi::c_int {
            'port_c_scope_31785: {
                let fresh26 = &raw mut *rho.offset(p as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as ::core::ffi::c_ulong)
                        .wrapping_mul((p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_31787: {
                    m = 0 as ::core::ffi::c_int;
                    while m < p + 1 as ::core::ffi::c_int {
                        'port_c_scope_31791: {
                            let fresh27 = &raw mut *(*rho.offset(p as isize)).offset(m as isize);
                            *fresh27 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as ::core::ffi::c_ulong)
                                    .wrapping_mul(
                                        *(*irr_count.offset(p as isize)).offset(m as isize)
                                            as ::core::ffi::c_ulong,
                                    ),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_31793: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(m as isize) {
                                    'port_c_scope_31797: {
                                        let fresh28 = &raw mut *(*(*rho.offset(p as isize))
                                            .offset(m as isize))
                                        .offset(q as isize);
                                        *fresh28 = malloc(
                                            (::core::mem::size_of::<dcomplex>()
                                                as ::core::ffi::c_ulong)
                                                .wrapping_mul(
                                                    (CGlobals::MatDim2 * CGlobals::MatDim2)
                                                        as ::core::ffi::c_ulong,
                                                ),
                                        )
                                            as *mut dcomplex;
                                    }
                                    q += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
            }
            p += 1;
        }
    }
    sigma = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(2 as ::core::ffi::c_ulong),
    ) as *mut *mut *mut *mut *mut *mut dcomplex;
    'port_c_scope_27143: {
        eta_loop = 0 as ::core::ffi::c_int;
        while eta_loop < 2 as ::core::ffi::c_int {
            'port_c_scope_31521: {
                let fresh29 = &raw mut *sigma.offset(eta_loop as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>()
                        as ::core::ffi::c_ulong)
                        .wrapping_mul(CGlobals::Ng as ::core::ffi::c_ulong),
                ) as *mut *mut *mut *mut *mut dcomplex;
                'port_c_scope_31523: {
                    omg = 0 as ::core::ffi::c_int;
                    while omg < CGlobals::Ng {
                        'port_c_scope_31527: {
                            let fresh30 =
                                &raw mut *(*sigma.offset(eta_loop as isize)).offset(omg as isize);
                            *fresh30 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut dcomplex>()
                                    as ::core::ffi::c_ulong)
                                    .wrapping_mul(3 as ::core::ffi::c_ulong),
                            )
                                as *mut *mut *mut *mut dcomplex;
                            'port_c_scope_31529: {
                                xyz = 0 as ::core::ffi::c_int;
                                while xyz < 3 as ::core::ffi::c_int {
                                    'port_c_scope_31533: {
                                        let fresh31 = &raw mut *(*(*sigma
                                            .offset(eta_loop as isize))
                                        .offset(omg as isize))
                                        .offset(xyz as isize);
                                        *fresh31 = malloc(
                                            (::core::mem::size_of::<*mut *mut dcomplex>()
                                                as ::core::ffi::c_ulong)
                                                .wrapping_mul(
                                                    (pth + 1 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_ulong,
                                                ),
                                        )
                                            as *mut *mut *mut dcomplex;
                                        'port_c_scope_31535: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < pth + 1 as ::core::ffi::c_int {
                                                'port_c_scope_31539: {
                                                    let fresh32 = &raw mut *(*(*(*sigma
                                                        .offset(eta_loop as isize))
                                                    .offset(omg as isize))
                                                    .offset(xyz as isize))
                                                    .offset(p as isize);
                                                    *fresh32 = malloc(
                                                        (::core::mem::size_of::<*mut dcomplex>()
                                                            as ::core::ffi::c_ulong)
                                                            .wrapping_mul(
                                                                (p + 1 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_ulong,
                                                            ),
                                                    )
                                                        as *mut *mut dcomplex;
                                                    'port_c_scope_31541: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < p + 1 as ::core::ffi::c_int {
                                                            'port_c_scope_31545: {
                                                                let fresh33 =
                                                                    &raw mut *(*(*(*(*sigma
                                                                        .offset(
                                                                            eta_loop as isize,
                                                                        ))
                                                                    .offset(omg as isize))
                                                                    .offset(xyz as isize))
                                                                    .offset(p as isize))
                                                                    .offset(m as isize);
                                                                *fresh33 = malloc(
                                                                    (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
                                                                        .wrapping_mul(
                                                                            *(*irr_count.offset(p as isize)).offset(m as isize)
                                                                                as ::core::ffi::c_ulong,
                                                                        ),
                                                                ) as *mut dcomplex;
                                                                'port_c_scope_31547: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < *(*irr_count
                                                                        .offset(p as isize))
                                                                    .offset(m as isize)
                                                                    {
                                                                        'port_c_scope_31551: {
                                                                            *(*(*(*(*(*sigma.offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(xyz as isize))
                                                                                .offset(p as isize))
                                                                                .offset(m as isize))
                                                                                .offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            m += 1;
                                                        }
                                                    }
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    xyz += 1;
                                }
                            }
                        }
                        omg += 1;
                    }
                }
            }
            eta_loop += 1;
        }
    }
    Hk = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim2 * CGlobals::MatDim2) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    Sk = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim2 * CGlobals::MatDim2) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    WF = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim2 * CGlobals::MatDim2) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::MatDim2 as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    P = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(3 as ::core::ffi::c_ulong),
    ) as *mut *mut dcomplex;
    'port_c_scope_27149: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_31424: {
                let fresh34 = &raw mut *P.offset(i as isize);
                *fresh34 = malloc(
                    (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong).wrapping_mul(
                        (CGlobals::MatDim2 * CGlobals::MatDim2) as ::core::ffi::c_ulong,
                    ),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    realomega_val = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::Ng as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    ));
    CGlobals::Egap[0 as ::core::ffi::c_int as usize] = 1.0e+10f64;
    domega = (CGlobals::omega_max - CGlobals::omega_min)
        / (CGlobals::Ng - 3 as ::core::ffi::c_int) as ::core::ffi::c_double;
    *realomega_val.offset(0 as ::core::ffi::c_int as isize) = CGlobals::omega_min;
    *realomega_val.offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::omega_min + 1.0f64 * domega / 3.0f64;
    *realomega_val.offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::omega_min + 2.0f64 * domega / 3.0f64;
    'port_c_scope_27158: {
        omg = 3 as ::core::ffi::c_int;
        while omg < CGlobals::Ng {
            'port_c_scope_31289: {
                omega0 = CGlobals::omega_min
                    + (omg - 2 as ::core::ffi::c_int) as ::core::ffi::c_double * domega;
                *realomega_val.offset(omg as isize) = omega0;
            }
            omg += 1;
        }
    }
    'port_c_scope_27159: {
        kloop = kloop_s;
        while kloop <= kloop_e {
            'port_c_scope_29521: {
                if myid == Host_ID {
                    'port_c_scope_31254: {
                        printf(
                            b"For myid=0, kloop=%5d / %5d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            kloop,
                            kloop_e,
                        );
                        fflush(CGlobals::stdout);
                    }
                }
                dtime(&raw mut Stime);
                k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                Calc_Hk_Sk_NC(Hk, Sk, k1, k2, k3);
                lapack_zhegvx(CGlobals::MatDim2, Hk, Sk, WF, eval);
                'port_c_scope_29529: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim2 {
                        'port_c_scope_31120: {
                            x = (*eval.offset(i as isize) - CGlobals::ChemP) * be;
                            if x <= -max_x {
                                x = -max_x;
                            }
                            if max_x <= x {
                                x = max_x;
                            }
                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                            *eval.offset(i as isize) += CGlobals::scissor * (1.0f64 - FermiF);
                        }
                        i += 1;
                    }
                }
                if *eval.offset(CGlobals::No[0 as ::core::ffi::c_int as usize] as isize)
                    - *eval.offset(
                        (CGlobals::No[0 as ::core::ffi::c_int as usize] - 1 as ::core::ffi::c_int)
                            as isize,
                    )
                    < CGlobals::Egap[0 as ::core::ffi::c_int as usize]
                {
                    'port_c_scope_31062: {
                        CGlobals::Egap[0 as ::core::ffi::c_int as usize] = *eval
                            .offset(CGlobals::No[0 as ::core::ffi::c_int as usize] as isize)
                            - *eval.offset(
                                (CGlobals::No[0 as ::core::ffi::c_int as usize]
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            );
                    }
                }
                Calc_Momentum_Matrix_NC(k1, k2, k3, WF, eval, P);
                dtime(&raw mut Etime);
                time0 += Etime - Stime;
                'port_c_scope_29534: {
                    eta_loop = 0 as ::core::ffi::c_int;
                    while eta_loop < 2 as ::core::ffi::c_int {
                        'port_c_scope_29538: {
                            eta = CGlobals::eta_val[eta_loop as usize];
                            dtime(&raw mut Stime);
                            'port_c_scope_29541: {
                                omg = 0 as ::core::ffi::c_int;
                                while omg < CGlobals::Ng {
                                    'port_c_scope_29559: {
                                        omega0 = *realomega_val.offset(omg as isize);
                                        'port_c_scope_29561: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim2 * CGlobals::MatDim2 {
                                                'port_c_scope_30961: {
                                                    *(*(*(*rho.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_29562: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim2 {
                                                'port_c_scope_30863: {
                                                    x = (*eval.offset(i as isize)
                                                        - CGlobals::ChemP)
                                                        * be;
                                                    if x <= -max_x {
                                                        x = -max_x;
                                                    }
                                                    if max_x <= x {
                                                        x = max_x;
                                                    }
                                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                    *(*(*(*rho.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset((i * CGlobals::MatDim2 + i) as isize) =
                                                        Complex(FermiF, 0.0f64);
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_29563: {
                                            p = 1 as ::core::ffi::c_int;
                                            while p <= pth {
                                                'port_c_scope_30033: {
                                                    if p == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_30825: {
                                                            ms = 0 as ::core::ffi::c_int;
                                                            me = p;
                                                        }
                                                    } else if p == 2 as ::core::ffi::c_int {
                                                        'port_c_scope_30828: {
                                                            ms = 1 as ::core::ffi::c_int;
                                                            me = 1 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                    'port_c_scope_30035: {
                                                        mm = ms;
                                                        while mm <= me {
                                                            'port_c_scope_30039: {
                                                                Omega.r = (2 as ::core::ffi::c_int
                                                                    * mm
                                                                    - p)
                                                                    as ::core::ffi::c_double
                                                                    * omega0;
                                                                Omega.i = eta;
                                                                'port_c_scope_30042: {
                                                                    q = 0 as ::core::ffi::c_int;
                                                                    while q < *(*irr_count
                                                                        .offset(p as isize))
                                                                    .offset(mm as isize)
                                                                    {
                                                                        'port_c_scope_30046: {
                                                                            Nxyz[0 as ::core::ffi::c_int as usize] = 0
                                                                                as ::core::ffi::c_int;
                                                                            Nxyz[1 as ::core::ffi::c_int as usize] = 0
                                                                                as ::core::ffi::c_int;
                                                                            Nxyz[2 as ::core::ffi::c_int as usize] = 0
                                                                                as ::core::ffi::c_int;
                                                                            Nxyz[3 as ::core::ffi::c_int as usize] = 0
                                                                                as ::core::ffi::c_int;
                                                                            Nxyz[4 as ::core::ffi::c_int as usize] = 0
                                                                                as ::core::ffi::c_int;
                                                                            Nxyz[5 as ::core::ffi::c_int as usize] = 0
                                                                                as ::core::ffi::c_int;
                                                                            'port_c_scope_30053: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < p {
                                                                                    'port_c_scope_30705: {
                                                                                        xyz = *(*(*(*irr_list.offset(p as isize))
                                                                                            .offset(mm as isize))
                                                                                            .offset(q as isize))
                                                                                            .offset(i as isize);
                                                                                        Nxyz[xyz as usize] += 1;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_30054: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::MatDim2
                                                                                    * CGlobals::MatDim2
                                                                                {
                                                                                    'port_c_scope_30678: {
                                                                                        *work_array.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_30055: {
                                                                                xyz = 0 as ::core::ffi::c_int;
                                                                                while xyz < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_30239: {
                                                                                        l0 = remove_one_and_get_pmq(
                                                                                            p,
                                                                                            mm,
                                                                                            q,
                                                                                            xyz,
                                                                                            &raw mut p02,
                                                                                            &raw mut m02,
                                                                                            &raw mut q02,
                                                                                        );
                                                                                        l1 = remove_one_and_get_pmq(
                                                                                            p,
                                                                                            mm,
                                                                                            q,
                                                                                            3 as ::core::ffi::c_int + xyz,
                                                                                            &raw mut p12,
                                                                                            &raw mut m12,
                                                                                            &raw mut q12,
                                                                                        );
                                                                                        if l0 == 1 as ::core::ffi::c_int {
                                                                                            'port_c_scope_30444: {
                                                                                                alphai = Nxyz[xyz as usize] as ::core::ffi::c_double
                                                                                                    / p as ::core::ffi::c_double;
                                                                                                alpha = Complex(alphai, 0.0f64);
                                                                                                beta = Complex(1.0f64, 0.0f64);
                                                                                                m = CGlobals::MatDim2;
                                                                                                n = CGlobals::MatDim2;
                                                                                                k = CGlobals::MatDim2;
                                                                                                zgemm_(
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    &raw mut m,
                                                                                                    &raw mut n,
                                                                                                    &raw mut k,
                                                                                                    &raw mut alpha,
                                                                                                    *P.offset(xyz as isize),
                                                                                                    &raw mut m,
                                                                                                    *(*(*rho.offset(p02 as isize)).offset(m02 as isize))
                                                                                                        .offset(q02 as isize),
                                                                                                    &raw mut k,
                                                                                                    &raw mut beta,
                                                                                                    work_array,
                                                                                                    &raw mut m,
                                                                                                );
                                                                                                alpha = Complex(-alphai, 0.0f64);
                                                                                                beta = Complex(1.0f64, 0.0f64);
                                                                                                m = CGlobals::MatDim2;
                                                                                                n = CGlobals::MatDim2;
                                                                                                k = CGlobals::MatDim2;
                                                                                                zgemm_(
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    &raw mut m,
                                                                                                    &raw mut n,
                                                                                                    &raw mut k,
                                                                                                    &raw mut alpha,
                                                                                                    *(*(*rho.offset(p02 as isize)).offset(m02 as isize))
                                                                                                        .offset(q02 as isize),
                                                                                                    &raw mut m,
                                                                                                    *P.offset(xyz as isize),
                                                                                                    &raw mut k,
                                                                                                    &raw mut beta,
                                                                                                    work_array,
                                                                                                    &raw mut m,
                                                                                                );
                                                                                            }
                                                                                        }
                                                                                        if l1 == 1 as ::core::ffi::c_int {
                                                                                            'port_c_scope_30245: {
                                                                                                betai = Nxyz[(3 as ::core::ffi::c_int + xyz) as usize]
                                                                                                    as ::core::ffi::c_double / p as ::core::ffi::c_double;
                                                                                                alpha = Complex(-betai, 0.0f64);
                                                                                                beta = Complex(1.0f64, 0.0f64);
                                                                                                m = CGlobals::MatDim2;
                                                                                                n = CGlobals::MatDim2;
                                                                                                k = CGlobals::MatDim2;
                                                                                                zgemm_(
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    &raw mut m,
                                                                                                    &raw mut n,
                                                                                                    &raw mut k,
                                                                                                    &raw mut alpha,
                                                                                                    *P.offset(xyz as isize),
                                                                                                    &raw mut m,
                                                                                                    *(*(*rho.offset(p12 as isize)).offset(m12 as isize))
                                                                                                        .offset(q12 as isize),
                                                                                                    &raw mut k,
                                                                                                    &raw mut beta,
                                                                                                    work_array,
                                                                                                    &raw mut m,
                                                                                                );
                                                                                                alpha = Complex(betai, 0.0f64);
                                                                                                beta = Complex(1.0f64, 0.0f64);
                                                                                                m = CGlobals::MatDim2;
                                                                                                n = CGlobals::MatDim2;
                                                                                                k = CGlobals::MatDim2;
                                                                                                zgemm_(
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                                                                                        as *mut ::core::ffi::c_char,
                                                                                                    &raw mut m,
                                                                                                    &raw mut n,
                                                                                                    &raw mut k,
                                                                                                    &raw mut alpha,
                                                                                                    *(*(*rho.offset(p12 as isize)).offset(m12 as isize))
                                                                                                        .offset(q12 as isize),
                                                                                                    &raw mut m,
                                                                                                    *P.offset(xyz as isize),
                                                                                                    &raw mut k,
                                                                                                    &raw mut beta,
                                                                                                    work_array,
                                                                                                    &raw mut m,
                                                                                                );
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    xyz += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_30056: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < CGlobals::MatDim2 {
                                                                                    'port_c_scope_30060: {
                                                                                        em = *eval.offset(m as isize);
                                                                                        'port_c_scope_30062: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < CGlobals::MatDim2 {
                                                                                                'port_c_scope_30066: {
                                                                                                    en = *eval.offset(n as isize);
                                                                                                    ctmp1.r = Omega.r - (em - en);
                                                                                                    ctmp1.i = Omega.i;
                                                                                                    ctmp2 = Complex(1.0f64, 0.0f64);
                                                                                                    ctmp3 = Cdiv(ctmp2, ctmp1);
                                                                                                    ctmp1 = *work_array.offset((n * CGlobals::MatDim2 + m) as isize);
                                                                                                    *(*(*(*rho.offset(p as isize)).offset(mm as isize))
                                                                                                        .offset(q as isize))
                                                                                                        .offset((n * CGlobals::MatDim2 + m) as isize) = Cmul(ctmp1, ctmp3);
                                                                                                    if fabs(em - en) < dEcut {
                                                                                                        'port_c_scope_30076: {
                                                                                                            *(*(*(*rho.offset(p as isize)).offset(mm as isize))
                                                                                                                .offset(q as isize))
                                                                                                                .offset((n * CGlobals::MatDim2 + m) as isize) = Complex(
                                                                                                                0.0f64,
                                                                                                                0.0f64,
                                                                                                            );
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
                                                                        q += 1;
                                                                    }
                                                                }
                                                            }
                                                            mm += 1;
                                                        }
                                                    }
                                                }
                                                p += 1;
                                            }
                                        }
                                        'port_c_scope_29564: {
                                            p = 1 as ::core::ffi::c_int;
                                            while p <= pth {
                                                'port_c_scope_29568: {
                                                    if p == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_29995: {
                                                            ms = 0 as ::core::ffi::c_int;
                                                            me = p;
                                                        }
                                                    } else if p == 2 as ::core::ffi::c_int {
                                                        'port_c_scope_29998: {
                                                            ms = 1 as ::core::ffi::c_int;
                                                            me = 1 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                    'port_c_scope_29570: {
                                                        mm = ms;
                                                        while mm <= me {
                                                            'port_c_scope_29574: {
                                                                'port_c_scope_29575: {
                                                                    q = 0 as ::core::ffi::c_int;
                                                                    while q < *(*irr_count
                                                                        .offset(p as isize))
                                                                    .offset(mm as isize)
                                                                    {
                                                                        'port_c_scope_29579: {
                                                                            csum[0 as ::core::ffi::c_int as usize] = Complex(
                                                                                0.0f64,
                                                                                0.0f64,
                                                                            );
                                                                            csum[1 as ::core::ffi::c_int as usize] = Complex(
                                                                                0.0f64,
                                                                                0.0f64,
                                                                            );
                                                                            csum[2 as ::core::ffi::c_int as usize] = Complex(
                                                                                0.0f64,
                                                                                0.0f64,
                                                                            );
                                                                            'port_c_scope_29583: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_29808: {
                                                                                        'port_c_scope_29809: {
                                                                                            m = 0 as ::core::ffi::c_int;
                                                                                            while m < CGlobals::MatDim2 {
                                                                                                'port_c_scope_29813: {
                                                                                                    'port_c_scope_29814: {
                                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                                        while n < CGlobals::MatDim2 {
                                                                                                            'port_c_scope_29818: {
                                                                                                                ctmp1 = *(*P.offset(i as isize))
                                                                                                                    .offset((m * CGlobals::MatDim2 + n) as isize);
                                                                                                                ctmp2 = *(*(*(*rho.offset(p as isize)).offset(mm as isize))
                                                                                                                    .offset(q as isize))
                                                                                                                    .offset((m * CGlobals::MatDim2 + n) as isize);
                                                                                                                csum[i as usize].r += ctmp1.r * ctmp2.r + ctmp1.i * ctmp2.i;
                                                                                                                csum[i as usize].i += ctmp1.r * ctmp2.i - ctmp1.i * ctmp2.r;
                                                                                                            }
                                                                                                            n += 1;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                m += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_29584: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_29766: {
                                                                                        csum[i as usize].r
                                                                                            *= *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                                        csum[i as usize].i
                                                                                            *= *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            *(*(*(*(*(*sigma.offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(p as isize))
                                                                                .offset(mm as isize))
                                                                                .offset(q as isize) = Cadd(
                                                                                *(*(*(*(*(*sigma.offset(eta_loop as isize))
                                                                                    .offset(omg as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(mm as isize))
                                                                                    .offset(q as isize),
                                                                                csum[0 as ::core::ffi::c_int as usize],
                                                                            );
                                                                            *(*(*(*(*(*sigma.offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(p as isize))
                                                                                .offset(mm as isize))
                                                                                .offset(q as isize) = Cadd(
                                                                                *(*(*(*(*(*sigma.offset(eta_loop as isize))
                                                                                    .offset(omg as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(mm as isize))
                                                                                    .offset(q as isize),
                                                                                csum[1 as ::core::ffi::c_int as usize],
                                                                            );
                                                                            *(*(*(*(*(*sigma.offset(eta_loop as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(p as isize))
                                                                                .offset(mm as isize))
                                                                                .offset(q as isize) = Cadd(
                                                                                *(*(*(*(*(*sigma.offset(eta_loop as isize))
                                                                                    .offset(omg as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(mm as isize))
                                                                                    .offset(q as isize),
                                                                                csum[2 as ::core::ffi::c_int as usize],
                                                                            );
                                                                        }
                                                                        q += 1;
                                                                    }
                                                                }
                                                            }
                                                            mm += 1;
                                                        }
                                                    }
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    omg += 1;
                                }
                            }
                            dtime(&raw mut Etime);
                            time2 += Etime - Stime;
                        }
                        eta_loop += 1;
                    }
                }
            }
            kloop += 1;
        }
    }
    'port_c_scope_27160: {
        eta_loop = 0 as ::core::ffi::c_int;
        while eta_loop < 2 as ::core::ffi::c_int {
            'port_c_scope_29175: {
                'port_c_scope_29176: {
                    omg = 0 as ::core::ffi::c_int;
                    while omg < CGlobals::Ng {
                        'port_c_scope_29180: {
                            omega0 = *realomega_val.offset(omg as isize);
                            kappa = Complex(0.0f64, -1.0f64 / omega0);
                            kappa_p = Complex(1.0f64, 0.0f64);
                            f = 1.0f64 / (CGlobals::tweight * Cell_Volume);
                            'port_c_scope_29185: {
                                p = 1 as ::core::ffi::c_int;
                                while p <= pth {
                                    'port_c_scope_29189: {
                                        kappa_p = Cmul(kappa, kappa_p);
                                        mkappa_p.r = -kappa_p.r * f;
                                        mkappa_p.i = -kappa_p.i * f;
                                        if p == 1 as ::core::ffi::c_int {
                                            'port_c_scope_29399: {
                                                ms = 0 as ::core::ffi::c_int;
                                                me = p;
                                            }
                                        } else if p == 2 as ::core::ffi::c_int {
                                            'port_c_scope_29402: {
                                                ms = 1 as ::core::ffi::c_int;
                                                me = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                        'port_c_scope_29194: {
                                            mm = ms;
                                            while mm <= me {
                                                'port_c_scope_29198: {
                                                    'port_c_scope_29199: {
                                                        q = 0 as ::core::ffi::c_int;
                                                        while q < *(*irr_count.offset(p as isize))
                                                            .offset(mm as isize)
                                                        {
                                                            'port_c_scope_29203: {
                                                                *(*(*(*(*(*sigma.offset(
                                                                    eta_loop as isize,
                                                                ))
                                                                .offset(omg as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize))
                                                                .offset(mm as isize))
                                                                .offset(q as isize) = Cmul(
                                                                    *(*(*(*(*(*sigma.offset(
                                                                        eta_loop as isize,
                                                                    ))
                                                                    .offset(omg as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize),
                                                                    mkappa_p,
                                                                );
                                                                *(*(*(*(*(*sigma.offset(
                                                                    eta_loop as isize,
                                                                ))
                                                                .offset(omg as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize))
                                                                .offset(mm as isize))
                                                                .offset(q as isize) = Cmul(
                                                                    *(*(*(*(*(*sigma.offset(
                                                                        eta_loop as isize,
                                                                    ))
                                                                    .offset(omg as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize),
                                                                    mkappa_p,
                                                                );
                                                                *(*(*(*(*(*sigma.offset(
                                                                    eta_loop as isize,
                                                                ))
                                                                .offset(omg as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize))
                                                                .offset(mm as isize))
                                                                .offset(q as isize) = Cmul(
                                                                    *(*(*(*(*(*sigma.offset(
                                                                        eta_loop as isize,
                                                                    ))
                                                                    .offset(omg as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(mm as isize))
                                                                    .offset(q as isize),
                                                                    mkappa_p,
                                                                );
                                                            }
                                                            q += 1;
                                                        }
                                                    }
                                                }
                                                mm += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                        }
                        omg += 1;
                    }
                }
            }
            eta_loop += 1;
        }
    }
    dtime(&raw mut Stime);
    MPI_Allreduce(
        MPI_IN_PLACE,
        (&raw mut CGlobals::Egap as *mut ::core::ffi::c_double)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
            as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
    );
    'port_c_scope_27163: {
        eta_loop = 0 as ::core::ffi::c_int;
        while eta_loop < 2 as ::core::ffi::c_int {
            'port_c_scope_28857: {
                'port_c_scope_28858: {
                    omg = 0 as ::core::ffi::c_int;
                    while omg < CGlobals::Ng {
                        'port_c_scope_28862: {
                            'port_c_scope_28863: {
                                p = 1 as ::core::ffi::c_int;
                                while p <= pth {
                                    'port_c_scope_28867: {
                                        if p == 1 as ::core::ffi::c_int {
                                            'port_c_scope_29082: {
                                                ms = 0 as ::core::ffi::c_int;
                                                me = p;
                                            }
                                        } else if p == 2 as ::core::ffi::c_int {
                                            'port_c_scope_29085: {
                                                ms = 1 as ::core::ffi::c_int;
                                                me = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                        'port_c_scope_28869: {
                                            mm = ms;
                                            while mm <= me {
                                                'port_c_scope_28873: {
                                                    MPI_Allreduce(
                                                        MPI_IN_PLACE,
                                                        (*(*(*(*(*sigma
                                                            .offset(eta_loop as isize))
                                                        .offset(omg as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut dcomplex
                                                            as *mut ::core::ffi::c_void,
                                                        2 as ::core::ffi::c_int
                                                            * *(*irr_count.offset(p as isize))
                                                                .offset(mm as isize),
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        &raw mut CGlobals::ompi_mpi_op_sum
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Op,
                                                        &raw mut CGlobals::ompi_mpi_comm_world
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Comm,
                                                    );
                                                    MPI_Allreduce(
                                                        MPI_IN_PLACE,
                                                        (*(*(*(*(*sigma
                                                            .offset(eta_loop as isize))
                                                        .offset(omg as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut dcomplex
                                                            as *mut ::core::ffi::c_void,
                                                        2 as ::core::ffi::c_int
                                                            * *(*irr_count.offset(p as isize))
                                                                .offset(mm as isize),
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        &raw mut CGlobals::ompi_mpi_op_sum
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Op,
                                                        &raw mut CGlobals::ompi_mpi_comm_world
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Comm,
                                                    );
                                                    MPI_Allreduce(
                                                        MPI_IN_PLACE,
                                                        (*(*(*(*(*sigma
                                                            .offset(eta_loop as isize))
                                                        .offset(omg as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut dcomplex
                                                            as *mut ::core::ffi::c_void,
                                                        2 as ::core::ffi::c_int
                                                            * *(*irr_count.offset(p as isize))
                                                                .offset(mm as isize),
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        &raw mut CGlobals::ompi_mpi_op_sum
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Op,
                                                        &raw mut CGlobals::ompi_mpi_comm_world
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Comm,
                                                    );
                                                }
                                                mm += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                        }
                        omg += 1;
                    }
                }
            }
            eta_loop += 1;
        }
    }
    dtime(&raw mut Etime);
    time3 += Etime - Stime;
    p = 2 as ::core::ffi::c_int;
    mm = 1 as ::core::ffi::c_int;
    eta_loop = 0 as ::core::ffi::c_int;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut w: [::core::ffi::c_double; 4] = [0.; 4];
    let mut b: [dcomplex; 4] = [dcomplex { r: 0., i: 0. }; 4];
    let mut c: [dcomplex; 4] = [dcomplex { r: 0., i: 0. }; 4];
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(16 as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_27172: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            w[i as usize] = *realomega_val.offset(i as isize);
            i += 1;
        }
    }
    'port_c_scope_27173: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_28754: {
                'port_c_scope_28755: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 4 as ::core::ffi::c_int {
                        'port_c_scope_28759: {
                            *A.offset((j * 4 as ::core::ffi::c_int + i) as isize) =
                                pow(w[i as usize], j as ::core::ffi::c_double);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Calc_Inverse(4 as ::core::ffi::c_int, A);
    'port_c_scope_27175: {
        xyz = 0 as ::core::ffi::c_int;
        while xyz < 3 as ::core::ffi::c_int {
            'port_c_scope_28372: {
                'port_c_scope_28373: {
                    q = 0 as ::core::ffi::c_int;
                    while q < *(*irr_count.offset(p as isize)).offset(mm as isize) {
                        'port_c_scope_28377: {
                            'port_c_scope_28378: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 4 as ::core::ffi::c_int {
                                    'port_c_scope_28615: {
                                        b[i as usize].r = (*(*(*(*(*(*sigma
                                            .offset(eta_loop as isize))
                                        .offset(i as isize))
                                        .offset(xyz as isize))
                                        .offset(p as isize))
                                        .offset(mm as isize))
                                        .offset(q as isize))
                                        .r * w[i as usize]
                                            * w[i as usize];
                                        b[i as usize].i = (*(*(*(*(*(*sigma
                                            .offset(eta_loop as isize))
                                        .offset(i as isize))
                                        .offset(xyz as isize))
                                        .offset(p as isize))
                                        .offset(mm as isize))
                                        .offset(q as isize))
                                        .i * w[i as usize]
                                            * w[i as usize];
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_28379: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 4 as ::core::ffi::c_int {
                                    'port_c_scope_28524: {
                                        c[i as usize] = Complex(0.0f64, 0.0f64);
                                        'port_c_scope_28526: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < 4 as ::core::ffi::c_int {
                                                'port_c_scope_28530: {
                                                    c[i as usize].r += *A.offset(
                                                        (j * 4 as ::core::ffi::c_int + i) as isize,
                                                    ) * b[j as usize].r;
                                                    c[i as usize].i += *A.offset(
                                                        (j * 4 as ::core::ffi::c_int + i) as isize,
                                                    ) * b[j as usize].i;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_28380: {
                                omg = 0 as ::core::ffi::c_int;
                                while omg < CGlobals::Ng {
                                    'port_c_scope_28384: {
                                        omega0 = *realomega_val.offset(omg as isize);
                                        (*(*(*(*(*(*sigma.offset(eta_loop as isize))
                                            .offset(omg as isize))
                                        .offset(xyz as isize))
                                        .offset(p as isize))
                                        .offset(mm as isize))
                                        .offset(q as isize))
                                        .r -= c[0 as ::core::ffi::c_int as usize].r
                                            / (omega0 * omega0)
                                            + c[1 as ::core::ffi::c_int as usize].r / omega0
                                            + c[2 as ::core::ffi::c_int as usize].r;
                                        (*(*(*(*(*(*sigma.offset(eta_loop as isize))
                                            .offset(omg as isize))
                                        .offset(xyz as isize))
                                        .offset(p as isize))
                                        .offset(mm as isize))
                                        .offset(q as isize))
                                        .i -= c[0 as ::core::ffi::c_int as usize].i
                                            / (omega0 * omega0)
                                            + c[1 as ::core::ffi::c_int as usize].i / omega0
                                            + c[2 as ::core::ffi::c_int as usize].i;
                                    }
                                    omg += 1;
                                }
                            }
                        }
                        q += 1;
                    }
                }
            }
            xyz += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    'port_c_scope_27177: {
        p = 1 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_27724: {
                if p == 1 as ::core::ffi::c_int {
                    'port_c_scope_28327: {
                        ms = 0 as ::core::ffi::c_int;
                        me = p;
                    }
                } else if p == 2 as ::core::ffi::c_int {
                    'port_c_scope_28330: {
                        ms = 1 as ::core::ffi::c_int;
                        me = 1 as ::core::ffi::c_int;
                    }
                }
                'port_c_scope_27726: {
                    mm = ms;
                    while mm <= me {
                        'port_c_scope_27730: {
                            'port_c_scope_27731: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(mm as isize) {
                                    'port_c_scope_27735: {
                                        'port_c_scope_27736: {
                                            omg = 0 as ::core::ffi::c_int;
                                            while omg < CGlobals::Ng {
                                                'port_c_scope_27740: {
                                                    omega0 = *realomega_val.offset(omg as isize);
                                                    x0 = CGlobals::Egap
                                                        [0 as ::core::ffi::c_int as usize]
                                                        - 1.0e-5f64;
                                                    f1 = 0.5f64
                                                        * (erf(1.0e+5f64 * (omega0 - x0)) + 1.0f64);
                                                    f0 = 1.0f64 - f1;
                                                    (*(*(*(*(*(*sigma.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(omg as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .r = f0
                                                        * (*(*(*(*(*(*sigma.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .r
                                                        + f1 * (*(*(*(*(*(*sigma.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .r;
                                                    (*(*(*(*(*(*sigma.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(omg as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .r = f0
                                                        * (*(*(*(*(*(*sigma.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .r
                                                        + f1 * (*(*(*(*(*(*sigma.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .r;
                                                    (*(*(*(*(*(*sigma.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(omg as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .r = f0
                                                        * (*(*(*(*(*(*sigma.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .r
                                                        + f1 * (*(*(*(*(*(*sigma.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .r;
                                                    (*(*(*(*(*(*sigma.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(omg as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .i = f0
                                                        * (*(*(*(*(*(*sigma.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .i
                                                        + f1 * (*(*(*(*(*(*sigma.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .i;
                                                    (*(*(*(*(*(*sigma.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(omg as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .i = f0
                                                        * (*(*(*(*(*(*sigma.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .i
                                                        + f1 * (*(*(*(*(*(*sigma.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .i;
                                                    (*(*(*(*(*(*sigma.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(omg as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(p as isize))
                                                    .offset(mm as isize))
                                                    .offset(q as isize))
                                                    .i = f0
                                                        * (*(*(*(*(*(*sigma.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .i
                                                        + f1 * (*(*(*(*(*(*sigma.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(omg as isize))
                                                        .offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(p as isize))
                                                        .offset(mm as isize))
                                                        .offset(q as isize))
                                                        .i;
                                                }
                                                omg += 1;
                                            }
                                        }
                                    }
                                    q += 1;
                                }
                            }
                        }
                        mm += 1;
                    }
                }
            }
            p += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_27702: {
            save_dc_noncol(fname, CGlobals::Ng, sigma, irr_count, realomega_val);
        }
    }
    if measure_time != 0 {
        'port_c_scope_27677: {
            printf(
                b"myid=%2d time: %10.6f %10.6f %10.6f %10.6f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                time0,
                time1,
                time2,
                time3,
            );
        }
    }
    free(work_array as *mut ::core::ffi::c_void);
    'port_c_scope_27181: {
        p = 0 as ::core::ffi::c_int;
        while p < pth + 1 as ::core::ffi::c_int {
            'port_c_scope_27575: {
                'port_c_scope_27576: {
                    m = 0 as ::core::ffi::c_int;
                    while m < p + 1 as ::core::ffi::c_int {
                        'port_c_scope_27591: {
                            'port_c_scope_27592: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(m as isize) {
                                    'port_c_scope_27611: {
                                        free(
                                            *(*(*rho.offset(p as isize)).offset(m as isize))
                                                .offset(q as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    q += 1;
                                }
                            }
                            free(*(*rho.offset(p as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        m += 1;
                    }
                }
                free(*rho.offset(p as isize) as *mut ::core::ffi::c_void);
            }
            p += 1;
        }
    }
    free(rho as *mut ::core::ffi::c_void);
    'port_c_scope_27183: {
        eta_loop = 0 as ::core::ffi::c_int;
        while eta_loop < 2 as ::core::ffi::c_int {
            'port_c_scope_27402: {
                'port_c_scope_27403: {
                    omg = 0 as ::core::ffi::c_int;
                    while omg < CGlobals::Ng {
                        'port_c_scope_27419: {
                            'port_c_scope_27420: {
                                xyz = 0 as ::core::ffi::c_int;
                                while xyz < 3 as ::core::ffi::c_int {
                                    'port_c_scope_27440: {
                                        'port_c_scope_27441: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < pth + 1 as ::core::ffi::c_int {
                                                'port_c_scope_27465: {
                                                    'port_c_scope_27466: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < p + 1 as ::core::ffi::c_int {
                                                            'port_c_scope_27493: {
                                                                free(
                                                                    *(*(*(*(*sigma.offset(
                                                                        eta_loop as isize,
                                                                    ))
                                                                    .offset(omg as isize))
                                                                    .offset(xyz as isize))
                                                                    .offset(p as isize))
                                                                    .offset(m as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            m += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*sigma.offset(eta_loop as isize))
                                                            .offset(omg as isize))
                                                        .offset(xyz as isize))
                                                        .offset(p as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                p += 1;
                                            }
                                        }
                                        free(
                                            *(*(*sigma.offset(eta_loop as isize))
                                                .offset(omg as isize))
                                            .offset(xyz as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    xyz += 1;
                                }
                            }
                            free(*(*sigma.offset(eta_loop as isize)).offset(omg as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        omg += 1;
                    }
                }
                free(*sigma.offset(eta_loop as isize) as *mut ::core::ffi::c_void);
            }
            eta_loop += 1;
        }
    }
    free(sigma as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    'port_c_scope_27189: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_27344: {
                free(*P.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(P as *mut ::core::ffi::c_void);
    free(realomega_val as *mut ::core::ffi::c_void);
    'port_c_scope_27192: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_27237: {
                'port_c_scope_27238: {
                    m = 0 as ::core::ffi::c_int;
                    while m <= p {
                        'port_c_scope_27253: {
                            'port_c_scope_27254: {
                                q = 0 as ::core::ffi::c_int;
                                while q < *(*irr_count.offset(p as isize)).offset(m as isize) {
                                    'port_c_scope_27274: {
                                        free(
                                            *(*(*irr_list.offset(p as isize)).offset(m as isize))
                                                .offset(q as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    q += 1;
                                }
                            }
                            free(*(*irr_list.offset(p as isize)).offset(m as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        m += 1;
                    }
                }
                free(*irr_list.offset(p as isize) as *mut ::core::ffi::c_void);
            }
            p += 1;
        }
    }
    free(irr_list as *mut ::core::ffi::c_void);
    'port_c_scope_27194: {
        p = 0 as ::core::ffi::c_int;
        while p <= pth {
            'port_c_scope_27206: {
                free(*irr_count.offset(p as isize) as *mut ::core::ffi::c_void);
            }
            p += 1;
        }
    }
    free(irr_count as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Input_para(mut file: *mut ::core::ffi::c_char) {
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut i_vec: [::core::ffi::c_int; 60] = [0; 60];
    let mut i_vec2: [::core::ffi::c_int; 60] = [0; 60];
    if input_open(file) == 0 as ::core::ffi::c_int {
        'port_c_scope_9372: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_string(
        b"out.filename\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        b"out\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i_vec2[0 as ::core::ffi::c_int as usize] = 11 as ::core::ffi::c_int;
    i_vec2[1 as ::core::ffi::c_int as usize] = 11 as ::core::ffi::c_int;
    i_vec2[2 as ::core::ffi::c_int as usize] = 11 as ::core::ffi::c_int;
    input_intv(
        b"Kgrids\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::Nk1 = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::Nk2 = i_vec[1 as ::core::ffi::c_int as usize];
    CGlobals::Nk3 = i_vec[2 as ::core::ffi::c_int as usize];
    input_double(
        b"omega.min\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::omega_min,
        0.01f64,
    );
    input_double(
        b"omega.max\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::omega_max,
        8.0f64,
    );
    CGlobals::omega_min = CGlobals::omega_min / eV2Hartree;
    CGlobals::omega_max = CGlobals::omega_max / eV2Hartree;
    input_logical(
        b"output.allrange\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::output_allrange,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"omega.grid\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Ng,
        100 as ::core::ffi::c_int,
    );
    input_double(
        b"eta0\0" as *const u8 as *const ::core::ffi::c_char,
        (&raw mut CGlobals::eta_val as *mut ::core::ffi::c_double)
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        1.0e-4f64,
    );
    input_double(
        b"eta\0" as *const u8 as *const ::core::ffi::c_char,
        (&raw mut CGlobals::eta_val as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        0.1f64,
    );
    CGlobals::eta_val[0 as ::core::ffi::c_int as usize] =
        CGlobals::eta_val[0 as ::core::ffi::c_int as usize] / eV2Hartree;
    CGlobals::eta_val[1 as ::core::ffi::c_int as usize] =
        CGlobals::eta_val[1 as ::core::ffi::c_int as usize] / eV2Hartree;
    input_double(
        b"scissor\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::scissor,
        0.0f64,
    );
    CGlobals::scissor = CGlobals::scissor / eV2Hartree;
    input_close();
}
pub unsafe extern "C" fn save_dc_col(
    mut fname: *mut ::core::ffi::c_char,
    mut Ng: ::core::ffi::c_int,
    mut sigma: *mut *mut *mut *mut *mut *mut *mut dcomplex,
    mut irr_count: *mut *mut ::core::ffi::c_int,
    mut realomega_val: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut xyz: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut omg: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut fp_dc: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut omega0: ::core::ffi::c_double = 0.;
    let mut fname_dc: [[::core::ffi::c_char; YOUSO10 as usize]; 2] = [[0; YOUSO10 as usize]; 2];
    let mut fname_dc_sum: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut cd_factor: ::core::ffi::c_double = 8.945280419f64;
    let mut buf1: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 2 as ::core::ffi::c_int;
    m = 1 as ::core::ffi::c_int;
    'port_c_scope_7737: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_8288: {
                sprintf(
                    &raw mut *(&raw mut fname_dc as *mut [::core::ffi::c_char; YOUSO10 as usize])
                        .offset(spin as isize) as *mut ::core::ffi::c_char,
                    b"%s.dc%d\0" as *const u8 as *const ::core::ffi::c_char,
                    fname,
                    spin,
                );
                fp_dc = fopen(
                    &raw mut *(&raw mut fname_dc as *mut [::core::ffi::c_char; YOUSO10 as usize])
                        .offset(spin as isize) as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp_dc != NULL.cast::<FILE>() {
                    'port_c_scope_8292: {
                        setvbuf(
                            fp_dc,
                            &raw mut buf1 as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                        if spin == 0 as ::core::ffi::c_int {
                            'port_c_scope_8641: {
                                fprintf(
                                    fp_dc,
                                    b"# 2nd order DC current tensor for up-spin states\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        } else {
                            'port_c_scope_8642: {
                                fprintf(
                                    fp_dc,
                                    b"# 2nd order DC current tensor for down-spin states\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        }
                        fprintf(
                            fp_dc,
                            b"# the unit: micro_A V^{-2}\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# The calculation was perfomed with the collinear DFT.\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# Egap (eV): %15.12f %15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            CGlobals::Egap[0 as ::core::ffi::c_int as usize] * eV2Hartree,
                            CGlobals::Egap[1 as ::core::ffi::c_int as usize] * eV2Hartree,
                        );
                        fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                        fprintf(
                            fp_dc,
                            b"#  1:energy in eV\n\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"#  2:Re_xxx*,  3:Im_xxx*,  4:Re_xxy*,  5:Im_xxy*,  6:Re_xxz*,  7:Im_xxz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"#  8:Re_xyx*,  9:Im_xyx*, 10:Re_xyy*, 11:Im_xyy*, 12:Re_xyz*, 13:Im_xyz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# 14:Re_xzx*, 15:Im_xzx*, 16:Re_xzy*, 17:Im_xzy*, 18:Re_xzz*, 19:Im_xzz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# 20:Re_yxx*, 21:Im_yxx*, 22:Re_yxy*, 23:Im_yxy*, 24:Re_yxz*, 25:Im_yxz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# 26:Re_yyx*, 27:Im_yyx*, 28:Re_yyy*, 29:Im_yyy*, 30:Re_yyz*, 31:Im_yyz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# 32:Re_yzx*, 33:Im_yzx*, 34:Re_yzy*, 35:Im_yzy*, 36:Re_yzz*, 37:Im_yzz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# 38:Re_zxx*, 39:Im_zxx*, 40:Re_zxy*, 41:Im_zxy*, 42:Re_zxz*, 43:Im_zxz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# 44:Re_zyx*, 45:Im_zyx*, 46:Re_zyy*, 47:Im_zyy*, 48:Re_zyz*, 49:Im_zyz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(
                            fp_dc,
                            b"# 50:Re_zzx*, 51:Im_zzx*, 52:Re_zzy*, 53:Im_zzy*, 54:Re_zzz*, 55:Im_zzz*\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                        fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                        'port_c_scope_8328: {
                            omg = 0 as ::core::ffi::c_int;
                            while omg < Ng {
                                'port_c_scope_8350: {
                                    omega0 = *realomega_val.offset(omg as isize);
                                    if CGlobals::output_allrange != 0
                                        || CGlobals::output_allrange == 0
                                            && 0.25f64
                                                * CGlobals::Egap[0 as ::core::ffi::c_int as usize]
                                                < omega0
                                    {
                                        'port_c_scope_8354: {
                                            fprintf(
                                                fp_dc,
                                                b"%15.12f \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                omega0 * eV2Hartree,
                                            );
                                            'port_c_scope_8356: {
                                                xyz = 0 as ::core::ffi::c_int;
                                                while xyz < 3 as ::core::ffi::c_int {
                                                    'port_c_scope_8368: {
                                                        'port_c_scope_8369: {
                                                            q = 0 as ::core::ffi::c_int;
                                                            while q < *(*irr_count
                                                                .offset(p as isize))
                                                            .offset(m as isize)
                                                            {
                                                                'port_c_scope_8373: {
                                                                    fprintf(
                                                                        fp_dc,
                                                                        b"%15.12f %15.12f \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        cd_factor
                                                                            * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(xyz as isize))
                                                                                .offset(p as isize))
                                                                                .offset(m as isize))
                                                                                .offset(q as isize))
                                                                                .r * 2.0f64,
                                                                        cd_factor
                                                                            * (*(*(*(*(*(*(*sigma.offset(spin as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(xyz as isize))
                                                                                .offset(p as isize))
                                                                                .offset(m as isize))
                                                                                .offset(q as isize))
                                                                                .i * 2.0f64,
                                                                    );
                                                                }
                                                                q += 1;
                                                            }
                                                        }
                                                    }
                                                    xyz += 1;
                                                }
                                            }
                                            fprintf(
                                                fp_dc,
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                                omg += 1;
                            }
                        }
                        fclose(fp_dc);
                        printf(
                            b"Saved: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut *(&raw mut fname_dc
                                as *mut [::core::ffi::c_char; YOUSO10 as usize])
                                .offset(spin as isize)
                                as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    'port_c_scope_8293: {
                        printf(
                            b"Failed to save %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut *(&raw mut fname_dc
                                as *mut [::core::ffi::c_char; YOUSO10 as usize])
                                .offset(spin as isize)
                                as *mut ::core::ffi::c_char,
                        );
                    }
                }
            }
            spin += 1;
        }
    }
    sprintf(
        &raw mut fname_dc_sum as *mut ::core::ffi::c_char,
        b"%s.dc\0" as *const u8 as *const ::core::ffi::c_char,
        fname,
    );
    fp_dc = fopen(
        &raw mut fname_dc_sum as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_dc != NULL.cast::<FILE>() {
        'port_c_scope_7741: {
            fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp_dc,
                b"# 2nd order DC current tensor contributed by the sum of the up and down spin states\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# the unit: micro_A V^{-2}\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# The calculation was perfomed with the collinear DFT.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# Egap (eV): %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Egap[0 as ::core::ffi::c_int as usize] * eV2Hartree,
                CGlobals::Egap[1 as ::core::ffi::c_int as usize] * eV2Hartree,
            );
            fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp_dc,
                b"#  1:energy in eV\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"#  2:Re_xxx*,  3:Im_xxx*,  4:Re_xxy*,  5:Im_xxy*,  6:Re_xxz*,  7:Im_xxz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"#  8:Re_xyx*,  9:Im_xyx*, 10:Re_xyy*, 11:Im_xyy*, 12:Re_xyz*, 13:Im_xyz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 14:Re_xzx*, 15:Im_xzx*, 16:Re_xzy*, 17:Im_xzy*, 18:Re_xzz*, 19:Im_xzz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 20:Re_yxx*, 21:Im_yxx*, 22:Re_yxy*, 23:Im_yxy*, 24:Re_yxz*, 25:Im_yxz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 26:Re_yyx*, 27:Im_yyx*, 28:Re_yyy*, 29:Im_yyy*, 30:Re_yyz*, 31:Im_yyz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 32:Re_yzx*, 33:Im_yzx*, 34:Re_yzy*, 35:Im_yzy*, 36:Re_yzz*, 37:Im_yzz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 38:Re_zxx*, 39:Im_zxx*, 40:Re_zxy*, 41:Im_zxy*, 42:Re_zxz*, 43:Im_zxz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 44:Re_zyx*, 45:Im_zyx*, 46:Re_zyy*, 47:Im_zyy*, 48:Re_zyz*, 49:Im_zyz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 50:Re_zzx*, 51:Im_zzx*, 52:Re_zzy*, 53:Im_zzy*, 54:Re_zzz*, 55:Im_zzz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_7771: {
                omg = 0 as ::core::ffi::c_int;
                while omg < Ng {
                    'port_c_scope_7792: {
                        omega0 = *realomega_val.offset(omg as isize);
                        if CGlobals::output_allrange != 0
                            || CGlobals::output_allrange == 0
                                && 0.25f64 * CGlobals::Egap[0 as ::core::ffi::c_int as usize]
                                    < omega0
                        {
                            'port_c_scope_7796: {
                                fprintf(
                                    fp_dc,
                                    b"%15.12f \0" as *const u8 as *const ::core::ffi::c_char,
                                    omega0 * eV2Hartree,
                                );
                                'port_c_scope_7798: {
                                    xyz = 0 as ::core::ffi::c_int;
                                    while xyz < 3 as ::core::ffi::c_int {
                                        'port_c_scope_7812: {
                                            'port_c_scope_7813: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < *(*irr_count.offset(p as isize))
                                                    .offset(m as isize)
                                                {
                                                    'port_c_scope_7817: {
                                                        if CGlobals::SpinP_switch
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_7820: {
                                                                fprintf(
                                                                    fp_dc,
                                                                    b"%15.12f %15.12f \0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    cd_factor
                                                                        * (*(*(*(*(*(*(*sigma
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(xyz as isize))
                                                                            .offset(p as isize))
                                                                            .offset(m as isize))
                                                                            .offset(q as isize))
                                                                            .r * 4.0f64,
                                                                    cd_factor
                                                                        * (*(*(*(*(*(*(*sigma
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(xyz as isize))
                                                                            .offset(p as isize))
                                                                            .offset(m as isize))
                                                                            .offset(q as isize))
                                                                            .i * 4.0f64,
                                                                );
                                                            }
                                                        } else {
                                                            'port_c_scope_7821: {
                                                                fprintf(
                                                                    fp_dc,
                                                                    b"%15.12f %15.12f \0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    cd_factor
                                                                        * ((*(*(*(*(*(*(*sigma
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(xyz as isize))
                                                                            .offset(p as isize))
                                                                            .offset(m as isize))
                                                                            .offset(q as isize))
                                                                            .r
                                                                            + (*(*(*(*(*(*(*sigma
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(xyz as isize))
                                                                                .offset(p as isize))
                                                                                .offset(m as isize))
                                                                                .offset(q as isize))
                                                                                .r) * 2.0f64,
                                                                    cd_factor
                                                                        * ((*(*(*(*(*(*(*sigma
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(omg as isize))
                                                                            .offset(xyz as isize))
                                                                            .offset(p as isize))
                                                                            .offset(m as isize))
                                                                            .offset(q as isize))
                                                                            .i
                                                                            + (*(*(*(*(*(*(*sigma
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(omg as isize))
                                                                                .offset(xyz as isize))
                                                                                .offset(p as isize))
                                                                                .offset(m as isize))
                                                                                .offset(q as isize))
                                                                                .i) * 2.0f64,
                                                                );
                                                            }
                                                        }
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                        xyz += 1;
                                    }
                                }
                                fprintf(fp_dc, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                        }
                    }
                    omg += 1;
                }
            }
            fclose(fp_dc);
            printf(
                b"Saved: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_dc_sum as *mut ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_7742: {
            printf(
                b"Failed to save %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_dc_sum as *mut ::core::ffi::c_char,
            );
        }
    };
}
pub unsafe extern "C" fn save_dc_noncol(
    mut fname: *mut ::core::ffi::c_char,
    mut Ng: ::core::ffi::c_int,
    mut sigma: *mut *mut *mut *mut *mut *mut dcomplex,
    mut irr_count: *mut *mut ::core::ffi::c_int,
    mut realomega_val: *mut ::core::ffi::c_double,
) {
    let mut xyz: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut omg: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut fp_dc: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fname_dc: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut cd_factor: ::core::ffi::c_double = 8.945280419f64;
    let mut omega0: ::core::ffi::c_double = 0.;
    let mut buf1: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 2 as ::core::ffi::c_int;
    m = 1 as ::core::ffi::c_int;
    sprintf(
        &raw mut fname_dc as *mut ::core::ffi::c_char,
        b"%s.dc\0" as *const u8 as *const ::core::ffi::c_char,
        fname,
    );
    fp_dc = fopen(
        &raw mut fname_dc as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_dc != NULL.cast::<FILE>() {
        'port_c_scope_8762: {
            setvbuf(
                fp_dc,
                &raw mut buf1 as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp_dc,
                b"# 2nd order DC current tensor\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# the unit: micro_A V^{-2}\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# The calculation was perfomed with the non-collinear DFT.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# Egap (eV): %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Egap[0 as ::core::ffi::c_int as usize] * eV2Hartree,
            );
            fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp_dc,
                b"#  1:energy in eV\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"#  2:Re_xxx*,  3:Im_xxx*,  4:Re_xxy*,  5:Im_xxy*,  6:Re_xxz*,  7:Im_xxz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"#  8:Re_xyx*,  9:Im_xyx*, 10:Re_xyy*, 11:Im_xyy*, 12:Re_xyz*, 13:Im_xyz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 14:Re_xzx*, 15:Im_xzx*, 16:Re_xzy*, 17:Im_xzy*, 18:Re_xzz*, 19:Im_xzz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 20:Re_yxx*, 21:Im_yxx*, 22:Re_yxy*, 23:Im_yxy*, 24:Re_yxz*, 25:Im_yxz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 26:Re_yyx*, 27:Im_yyx*, 28:Re_yyy*, 29:Im_yyy*, 30:Re_yyz*, 31:Im_yyz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 32:Re_yzx*, 33:Im_yzx*, 34:Re_yzy*, 35:Im_yzy*, 36:Re_yzz*, 37:Im_yzz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 38:Re_zxx*, 39:Im_zxx*, 40:Re_zxy*, 41:Im_zxy*, 42:Re_zxz*, 43:Im_zxz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 44:Re_zyx*, 45:Im_zyx*, 46:Re_zyy*, 47:Im_zyy*, 48:Re_zyz*, 49:Im_zyz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_dc,
                b"# 50:Re_zzx*, 51:Im_zzx*, 52:Re_zzy*, 53:Im_zzy*, 54:Re_zzz*, 55:Im_zzz*\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(fp_dc, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_8791: {
                omg = 0 as ::core::ffi::c_int;
                while omg < Ng {
                    'port_c_scope_8810: {
                        omega0 = *realomega_val.offset(omg as isize);
                        if CGlobals::output_allrange != 0
                            || CGlobals::output_allrange == 0
                                && 0.25f64 * CGlobals::Egap[0 as ::core::ffi::c_int as usize]
                                    < omega0
                        {
                            'port_c_scope_8814: {
                                fprintf(
                                    fp_dc,
                                    b"%15.12f \0" as *const u8 as *const ::core::ffi::c_char,
                                    omega0 * eV2Hartree,
                                );
                                'port_c_scope_8816: {
                                    xyz = 0 as ::core::ffi::c_int;
                                    while xyz < 3 as ::core::ffi::c_int {
                                        'port_c_scope_8828: {
                                            'port_c_scope_8829: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < *(*irr_count.offset(p as isize))
                                                    .offset(m as isize)
                                                {
                                                    'port_c_scope_8833: {
                                                        fprintf(
                                                            fp_dc,
                                                            b"%15.12f %15.12f \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            cd_factor
                                                                * (*(*(*(*(*(*sigma.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(omg as isize))
                                                                .offset(xyz as isize))
                                                                .offset(p as isize))
                                                                .offset(m as isize))
                                                                .offset(q as isize))
                                                                .r
                                                                * 2.0f64,
                                                            cd_factor
                                                                * (*(*(*(*(*(*sigma.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(omg as isize))
                                                                .offset(xyz as isize))
                                                                .offset(p as isize))
                                                                .offset(m as isize))
                                                                .offset(q as isize))
                                                                .i
                                                                * 2.0f64,
                                                        );
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                        xyz += 1;
                                    }
                                }
                                fprintf(fp_dc, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                        }
                    }
                    omg += 1;
                }
            }
            fclose(fp_dc);
            printf(
                b"Saved: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_dc as *mut ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_8763: {
            printf(
                b"Failed to save %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_dc as *mut ::core::ffi::c_char,
            );
        }
    };
}
pub unsafe extern "C" fn find_index(
    mut p: ::core::ffi::c_int,
    mut list: *mut ::core::ffi::c_int,
    mut xyz: ::core::ffi::c_int,
    mut independent_list: *mut *mut *mut ::core::ffi::c_int,
    mut independent_count: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = 0;
    let mut idx: *mut ::core::ffi::c_int = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul((p + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    if p <= 0 as ::core::ffi::c_int {
        'port_c_scope_32187: {
            result = -(1 as ::core::ffi::c_int);
        }
    } else {
        'port_c_scope_32188: {
            po = 0 as ::core::ffi::c_int;
            'port_c_scope_32190: {
                i = 0 as ::core::ffi::c_int;
                while i < p {
                    'port_c_scope_32293: {
                        if *list.offset(i as isize) == xyz && po == 0 as ::core::ffi::c_int {
                            'port_c_scope_32296: {
                                po = 1 as ::core::ffi::c_int;
                                j = i;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if po == 0 as ::core::ffi::c_int {
                'port_c_scope_32193: {
                    result = -(1 as ::core::ffi::c_int);
                }
            } else {
                'port_c_scope_32194: {
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_32196: {
                        i = 0 as ::core::ffi::c_int;
                        while i < p {
                            'port_c_scope_32243: {
                                if i != j {
                                    'port_c_scope_32246: {
                                        *idx.offset(k as isize) = *list.offset(i as isize);
                                        k += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    result = map_to_independent(
                        p - 1 as ::core::ffi::c_int,
                        idx,
                        *independent_list.offset((p - 1 as ::core::ffi::c_int) as isize),
                        *independent_count.offset((p - 1 as ::core::ffi::c_int) as isize),
                    );
                }
            }
        }
    }
    return result;
}
pub unsafe extern "C" fn Calc_Momentum_Matrix(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut P: *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut xyz_i: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut xyz: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut p0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut work_array: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    work_array = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    'port_c_scope_18491: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_19262: {
                *(*P.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_18492: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_18798: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_18801: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_18805: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            'port_c_scope_18816: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_18820: {
                                        'port_c_scope_18821: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_18825: {
                                                    sx = *(*(*(*(*CGlobals::OLPmo.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    sy = *(*(*(*(*CGlobals::OLPmo.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    sz = *(*(*(*(*CGlobals::OLPmo.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*(*P.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += sx * co;
                                                    (*(*P.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += sx * si;
                                                    (*(*P.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += sy * co;
                                                    (*(*P.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += sy * si;
                                                    (*(*P.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += sz * co;
                                                    (*(*P.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += sz * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    m = CGlobals::MatDim;
    n = CGlobals::MatDim;
    k = CGlobals::MatDim;
    beta = Complex(0.0f64, 0.0f64);
    'port_c_scope_18497: {
        xyz = 0 as ::core::ffi::c_int;
        while xyz < 3 as ::core::ffi::c_int {
            'port_c_scope_18674: {
                alpha = Complex(1.0f64, 0.0f64);
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    WF,
                    &raw mut m,
                    *P.offset(xyz as isize),
                    &raw mut k,
                    &raw mut beta,
                    work_array,
                    &raw mut m,
                );
                alpha = Complex(0.0f64, -1.0f64);
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    work_array,
                    &raw mut m,
                    WF,
                    &raw mut k,
                    &raw mut beta,
                    *P.offset(xyz as isize),
                    &raw mut m,
                );
            }
            xyz += 1;
        }
    }
    'port_c_scope_18498: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_18502: {
                'port_c_scope_18503: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::MatDim {
                        'port_c_scope_18507: {
                            'port_c_scope_18508: {
                                n = m;
                                while n < CGlobals::MatDim {
                                    'port_c_scope_18512: {
                                        ctmp1 = *(*P.offset(i as isize))
                                            .offset((n * CGlobals::MatDim + m) as isize);
                                        ctmp2 = *(*P.offset(i as isize))
                                            .offset((m * CGlobals::MatDim + n) as isize);
                                        ctmp3.r = 0.5f64 * (ctmp1.r + ctmp2.r);
                                        ctmp3.i = 0.5f64 * (ctmp1.i - ctmp2.i);
                                        *(*P.offset(i as isize))
                                            .offset((n * CGlobals::MatDim + m) as isize) = ctmp3;
                                        (*(*P.offset(i as isize))
                                            .offset((m * CGlobals::MatDim + n) as isize))
                                        .r = ctmp3.r;
                                        (*(*P.offset(i as isize))
                                            .offset((m * CGlobals::MatDim + n) as isize))
                                        .i = -ctmp3.i;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
pub unsafe extern "C" fn Calc_Momentum_Matrix_NC(
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut P: *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut xyz_i: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut xyz: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut p0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut work_array: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    work_array = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim2 * CGlobals::MatDim2) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    'port_c_scope_19366: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim2 * CGlobals::MatDim2 {
            'port_c_scope_20284: {
                *(*P.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_19367: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_19821: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_19824: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_19828: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            'port_c_scope_19839: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_19843: {
                                        'port_c_scope_19844: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_19848: {
                                                    sx = *(*(*(*(*CGlobals::OLPmo.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    sy = *(*(*(*(*CGlobals::OLPmo.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    sz = *(*(*(*(*CGlobals::OLPmo.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*(*P.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += sx * co;
                                                    (*(*P.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += sx * si;
                                                    (*(*P.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += sy * co;
                                                    (*(*P.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += sy * si;
                                                    (*(*P.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += sz * co;
                                                    (*(*P.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += sz * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_19368: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim {
            'port_c_scope_19681: {
                'port_c_scope_19682: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::MatDim {
                        'port_c_scope_19686: {
                            *(*P.offset(0 as ::core::ffi::c_int as isize)).offset(
                                ((CGlobals::MatDim + j) * CGlobals::MatDim2 + CGlobals::MatDim + i)
                                    as isize,
                            ) = *(*P.offset(0 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim2 + i) as isize);
                            *(*P.offset(1 as ::core::ffi::c_int as isize)).offset(
                                ((CGlobals::MatDim + j) * CGlobals::MatDim2 + CGlobals::MatDim + i)
                                    as isize,
                            ) = *(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim2 + i) as isize);
                            *(*P.offset(2 as ::core::ffi::c_int as isize)).offset(
                                ((CGlobals::MatDim + j) * CGlobals::MatDim2 + CGlobals::MatDim + i)
                                    as isize,
                            ) = *(*P.offset(2 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim2 + i) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    m = CGlobals::MatDim2;
    n = CGlobals::MatDim2;
    k = CGlobals::MatDim2;
    beta = Complex(0.0f64, 0.0f64);
    'port_c_scope_19373: {
        xyz = 0 as ::core::ffi::c_int;
        while xyz < 3 as ::core::ffi::c_int {
            'port_c_scope_19558: {
                alpha = Complex(1.0f64, 0.0f64);
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    WF,
                    &raw mut m,
                    *P.offset(xyz as isize),
                    &raw mut k,
                    &raw mut beta,
                    work_array,
                    &raw mut m,
                );
                alpha = Complex(0.0f64, -1.0f64);
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    work_array,
                    &raw mut m,
                    WF,
                    &raw mut k,
                    &raw mut beta,
                    *P.offset(xyz as isize),
                    &raw mut m,
                );
            }
            xyz += 1;
        }
    }
    'port_c_scope_19374: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_19386: {
                'port_c_scope_19387: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::MatDim2 {
                        'port_c_scope_19391: {
                            'port_c_scope_19392: {
                                n = m;
                                while n < CGlobals::MatDim2 {
                                    'port_c_scope_19396: {
                                        ctmp1 = *(*P.offset(i as isize))
                                            .offset((n * CGlobals::MatDim2 + m) as isize);
                                        ctmp2 = *(*P.offset(i as isize))
                                            .offset((m * CGlobals::MatDim2 + n) as isize);
                                        ctmp3.r = 0.5f64 * (ctmp1.r + ctmp2.r);
                                        ctmp3.i = 0.5f64 * (ctmp1.i - ctmp2.i);
                                        *(*P.offset(i as isize))
                                            .offset((n * CGlobals::MatDim2 + m) as isize) = ctmp3;
                                        (*(*P.offset(i as isize))
                                            .offset((m * CGlobals::MatDim2 + n) as isize))
                                        .r = ctmp3.r;
                                        (*(*P.offset(i as isize))
                                            .offset((m * CGlobals::MatDim2 + n) as isize))
                                        .i = -ctmp3.i;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(work_array as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_r_VNL_Matrix(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut SCI: *mut *mut dcomplex,
    mut r_VNL: *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut Rx: ::core::ffi::c_double = 0.;
    let mut Ry: ::core::ffi::c_double = 0.;
    let mut Rz: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut Ri: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut work_array: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    Ri = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(3 as ::core::ffi::c_ulong),
    ) as *mut *mut dcomplex;
    'port_c_scope_13586: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_15469: {
                let fresh9 = &raw mut *Ri.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong).wrapping_mul(
                        (CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong,
                    ),
                ) as *mut dcomplex;
                'port_c_scope_15471: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_15475: {
                            *(*Ri.offset(i as isize)).offset(j as isize) = Complex(0.0f64, 0.0f64);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    work_array = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    'port_c_scope_13588: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_14771: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_14774: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_14778: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            Rx = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize];
                            Ry = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize];
                            Rz = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize];
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            'port_c_scope_14792: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_14796: {
                                        'port_c_scope_14797: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_14801: {
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    sx = *(*(*(*(*(*CGlobals::OLPpo.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            * s;
                                                    sy = *(*(*(*(*(*CGlobals::OLPpo.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            * s;
                                                    sz = *(*(*(*(*(*CGlobals::OLPpo.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            )
                                                            * s;
                                                    (*(*Ri.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += (Rx * s - sx) * co;
                                                    (*(*Ri.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += (Rx * s - sx) * si;
                                                    (*(*Ri.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += (Ry * s - sy) * co;
                                                    (*(*Ri.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += (Ry * s - sy) * si;
                                                    (*(*Ri.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += (Rz * s - sz) * co;
                                                    (*(*Ri.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += (Rz * s - sz) * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    alpha = Complex(1.0f64, 0.0f64);
    beta = Complex(0.0f64, 0.0f64);
    m = CGlobals::MatDim;
    n = CGlobals::MatDim;
    k = CGlobals::MatDim;
    'port_c_scope_13594: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_14662: {
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    WF,
                    &raw mut m,
                    *Ri.offset(i as isize),
                    &raw mut k,
                    &raw mut beta,
                    work_array,
                    &raw mut m,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    work_array,
                    &raw mut m,
                    WF,
                    &raw mut k,
                    &raw mut beta,
                    *Ri.offset(i as isize),
                    &raw mut m,
                );
            }
            i += 1;
        }
    }
    m = CGlobals::MatDim;
    n = CGlobals::MatDim;
    k = CGlobals::MatDim;
    'port_c_scope_13598: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_14520: {
                alpha = Complex(1.0f64, 0.0f64);
                beta = Complex(0.0f64, 0.0f64);
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    *SCI.offset(0 as ::core::ffi::c_int as isize),
                    &raw mut m,
                    *Ri.offset(i as isize),
                    &raw mut k,
                    &raw mut beta,
                    *r_VNL.offset(i as isize),
                    &raw mut m,
                );
                alpha = Complex(-1.0f64, 0.0f64);
                beta = Complex(1.0f64, 0.0f64);
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    *Ri.offset(i as isize),
                    &raw mut m,
                    *SCI.offset(0 as ::core::ffi::c_int as isize),
                    &raw mut k,
                    &raw mut beta,
                    *r_VNL.offset(i as isize),
                    &raw mut m,
                );
            }
            i += 1;
        }
    }
    'port_c_scope_13599: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_14476: {
                'port_c_scope_14477: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_14481: {
                            *(*Ri.offset(i as isize)).offset(j as isize) = Complex(0.0f64, 0.0f64);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_13600: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_13920: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_13923: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_13927: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            Rx = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize];
                            Ry = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize];
                            Rz = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize];
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            'port_c_scope_13941: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_13945: {
                                        'port_c_scope_13946: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_13950: {
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*(*Ri.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += Rx * s * co;
                                                    (*(*Ri.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += Rx * s * si;
                                                    (*(*Ri.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += Ry * s * co;
                                                    (*(*Ri.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += Ry * s * si;
                                                    (*(*Ri.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += Rz * s * co;
                                                    (*(*Ri.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += Rz * s * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    alpha = Complex(1.0f64, 0.0f64);
    beta = Complex(0.0f64, 0.0f64);
    m = CGlobals::MatDim;
    n = CGlobals::MatDim;
    k = CGlobals::MatDim;
    'port_c_scope_13606: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_13729: {
                alpha = Complex(1.0f64, 0.0f64);
                beta = Complex(0.0f64, 0.0f64);
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    WF,
                    &raw mut m,
                    *Ri.offset(i as isize),
                    &raw mut k,
                    &raw mut beta,
                    work_array,
                    &raw mut m,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    work_array,
                    &raw mut m,
                    WF,
                    &raw mut k,
                    &raw mut beta,
                    *Ri.offset(i as isize),
                    &raw mut m,
                );
                alpha = Complex(1.0f64, 0.0f64);
                beta = Complex(1.0f64, 0.0f64);
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    *Ri.offset(i as isize),
                    &raw mut m,
                    *SCI.offset(0 as ::core::ffi::c_int as isize),
                    &raw mut k,
                    &raw mut beta,
                    *r_VNL.offset(i as isize),
                    &raw mut m,
                );
            }
            i += 1;
        }
    }
    'port_c_scope_13607: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_13651: {
                'port_c_scope_13652: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_13656: {
                            (*(*r_VNL.offset(i as isize)).offset(j as isize)).r -= (*(*SCI
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(j as isize))
                            .i;
                            (*(*r_VNL.offset(i as isize)).offset(j as isize)).r += (*(*SCI
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(j as isize))
                            .r;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_13608: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_13628: {
                free(*Ri.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Ri as *mut ::core::ffi::c_void);
    free(work_array as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Scissor_Matrix(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut scissor: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut SCI: *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut Rx: ::core::ffi::c_double = 0.;
    let mut Ry: ::core::ffi::c_double = 0.;
    let mut Rz: ::core::ffi::c_double = 0.;
    let mut SumSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut OLPBS: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    OLPBS = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(4 as ::core::ffi::c_ulong),
    ) as *mut *mut dcomplex;
    'port_c_scope_15555: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_18400: {
                let fresh10 = &raw mut *OLPBS.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong).wrapping_mul(
                        (CGlobals::MatDim * CGlobals::MatDim) as ::core::ffi::c_ulong,
                    ),
                ) as *mut dcomplex;
                'port_c_scope_18402: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_18406: {
                            *(*OLPBS.offset(i as isize)).offset(j as isize) =
                                Complex(0.0f64, 0.0f64);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    SumSk = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(4 as ::core::ffi::c_ulong),
    ) as *mut *mut dcomplex;
    'port_c_scope_15557: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_18363: {
                let fresh11 = &raw mut *SumSk.offset(i as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
                        .wrapping_mul(CGlobals::MatDim as ::core::ffi::c_ulong),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_15558: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_18287: {
                *(*SCI.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*SCI.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*SCI.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*SCI.offset(3 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_15559: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_17675: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_17678: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_17682: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            Rx = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize];
                            Ry = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize];
                            Rz = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize];
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            'port_c_scope_17696: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_17700: {
                                        'port_c_scope_17701: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_17705: {
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*(*OLPBS.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += s * co;
                                                    (*(*OLPBS.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += s * si;
                                                    (*(*OLPBS.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r -= Rx * s * si;
                                                    (*(*OLPBS.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += Rx * s * co;
                                                    (*(*OLPBS.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r -= Ry * s * si;
                                                    (*(*OLPBS.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += Ry * s * co;
                                                    (*(*OLPBS.offset(
                                                        3 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r -= Rz * s * si;
                                                    (*(*OLPBS.offset(
                                                        3 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += Rz * s * co;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_15560: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::No[spin as usize] {
            'port_c_scope_16214: {
                'port_c_scope_16215: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim {
                        'port_c_scope_17591: {
                            *(*SumSk.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                                Complex(0.0f64, 0.0f64);
                            *(*SumSk.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                                Complex(0.0f64, 0.0f64);
                            *(*SumSk.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                                Complex(0.0f64, 0.0f64);
                            *(*SumSk.offset(3 as ::core::ffi::c_int as isize)).offset(i as isize) =
                                Complex(0.0f64, 0.0f64);
                        }
                        i += 1;
                    }
                }
                'port_c_scope_16216: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim {
                        'port_c_scope_16990: {
                            'port_c_scope_16991: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::MatDim {
                                    'port_c_scope_16995: {
                                        (*(*SumSk.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(0 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .r
                                            - (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .i;
                                        (*(*SumSk.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(0 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .i
                                            + (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .r;
                                        (*(*SumSk.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(1 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .r
                                            - (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .i;
                                        (*(*SumSk.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(1 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .i
                                            + (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .r;
                                        (*(*SumSk.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(2 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .r
                                            - (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .i;
                                        (*(*SumSk.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(2 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .i
                                            + (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .r;
                                        (*(*SumSk.offset(3 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(3 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .r
                                            - (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .i;
                                        (*(*SumSk.offset(3 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i += (*WF.offset((m * CGlobals::MatDim + j) as isize)).r
                                            * (*(*OLPBS.offset(3 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                            .i
                                            + (*WF.offset((m * CGlobals::MatDim + j) as isize)).i
                                                * (*(*OLPBS
                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                .offset((j * CGlobals::MatDim + i) as isize))
                                                .r;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_16217: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim {
                        'port_c_scope_16221: {
                            'port_c_scope_16222: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::MatDim {
                                    'port_c_scope_16226: {
                                        (*(*SCI.offset(0 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .r += (*(*SumSk.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i;
                                        (*(*SCI.offset(0 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .i += (*(*SumSk.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r - (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i;
                                        (*(*SCI.offset(1 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .r += (*(*SumSk.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r + (*(*SumSk
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i;
                                        (*(*SCI.offset(1 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .i += (*(*SumSk.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r - (*(*SumSk
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r - (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i;
                                        (*(*SCI.offset(2 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .r += (*(*SumSk.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r + (*(*SumSk
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i;
                                        (*(*SCI.offset(2 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .i += (*(*SumSk.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r - (*(*SumSk
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r - (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i;
                                        (*(*SCI.offset(3 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .r += (*(*SumSk.offset(3 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r + (*(*SumSk
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i;
                                        (*(*SCI.offset(3 as ::core::ffi::c_int as isize))
                                            .offset((j * CGlobals::MatDim + i) as isize))
                                        .i += (*(*SumSk.offset(3 as ::core::ffi::c_int as isize))
                                            .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r - (*(*SumSk
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .i + (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .i * (*(*SumSk
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        .offset(j as isize))
                                        .r - (*(*SumSk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                        .r * (*(*SumSk
                                            .offset(3 as ::core::ffi::c_int as isize))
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
            }
            m += 1;
        }
    }
    'port_c_scope_15561: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim {
            'port_c_scope_15756: {
                'port_c_scope_15757: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::MatDim {
                        'port_c_scope_15761: {
                            (*(*SCI.offset(0 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .r = scissor
                                * ((*(*OLPBS.offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r - (*(*SCI.offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r);
                            (*(*SCI.offset(0 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .i = scissor
                                * ((*(*OLPBS.offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i - (*(*SCI.offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i);
                            (*(*SCI.offset(1 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .r = scissor
                                * ((*(*OLPBS.offset(1 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r - (*(*SCI.offset(1 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r);
                            (*(*SCI.offset(1 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .i = scissor
                                * ((*(*OLPBS.offset(1 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i - (*(*SCI.offset(1 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i);
                            (*(*SCI.offset(2 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .r = scissor
                                * ((*(*OLPBS.offset(2 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r - (*(*SCI.offset(2 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r);
                            (*(*SCI.offset(2 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .i = scissor
                                * ((*(*OLPBS.offset(2 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i - (*(*SCI.offset(2 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i);
                            (*(*SCI.offset(3 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .r = scissor
                                * ((*(*OLPBS.offset(3 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r - (*(*SCI.offset(3 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .r);
                            (*(*SCI.offset(3 as ::core::ffi::c_int as isize))
                                .offset((j * CGlobals::MatDim + i) as isize))
                            .i = scissor
                                * ((*(*OLPBS.offset(3 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i - (*(*SCI.offset(3 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::MatDim + i) as isize))
                                .i);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    alpha = Complex(1.0f64, 0.0f64);
    beta = Complex(0.0f64, 0.0f64);
    m = CGlobals::MatDim;
    n = CGlobals::MatDim;
    k = CGlobals::MatDim;
    'port_c_scope_15567: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_15634: {
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    WF,
                    &raw mut m,
                    *SCI.offset(i as isize),
                    &raw mut k,
                    &raw mut beta,
                    *OLPBS.offset(i as isize),
                    &raw mut m,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    *OLPBS.offset(i as isize),
                    &raw mut m,
                    WF,
                    &raw mut k,
                    &raw mut beta,
                    *SCI.offset(i as isize),
                    &raw mut m,
                );
            }
            i += 1;
        }
    }
    'port_c_scope_15568: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_15612: {
                free(*OLPBS.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(OLPBS as *mut ::core::ffi::c_void);
    'port_c_scope_15570: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_15582: {
                free(*SumSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SumSk as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Hk_Sk(
    mut Hk: *mut dcomplex,
    mut Sk: *mut dcomplex,
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut h: ::core::ffi::c_double = 0.;
    'port_c_scope_20382: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_20755: {
                *Hk.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Sk.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_20383: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_20387: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_20390: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_20394: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            'port_c_scope_20405: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_20409: {
                                        'port_c_scope_20410: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_20414: {
                                                    h = *(*(*(*(*CGlobals::Hks
                                                        .offset(spin as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*Hk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += h * co;
                                                    (*Hk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += h * si;
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*Sk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += s * co;
                                                    (*Sk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += s * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    };
}
pub unsafe extern "C" fn Calc_Hk_Sk_NC(
    mut Hk: *mut dcomplex,
    mut Sk: *mut dcomplex,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut h0: ::core::ffi::c_double = 0.;
    let mut h1: ::core::ffi::c_double = 0.;
    let mut h2: ::core::ffi::c_double = 0.;
    let mut h3: ::core::ffi::c_double = 0.;
    let mut ih0: ::core::ffi::c_double = 0.;
    let mut ih1: ::core::ffi::c_double = 0.;
    let mut ih2: ::core::ffi::c_double = 0.;
    'port_c_scope_20803: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim2 * CGlobals::MatDim2 {
            'port_c_scope_21618: {
                *Hk.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Sk.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_20804: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_20937: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_20940: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_20944: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            'port_c_scope_20955: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_20959: {
                                        'port_c_scope_20960: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_20964: {
                                                    h0 = *(*(*(*(*CGlobals::Hks.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    h1 = *(*(*(*(*CGlobals::Hks.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    h2 = *(*(*(*(*CGlobals::Hks.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    h3 = *(*(*(*(*CGlobals::Hks.offset(
                                                        3 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    ih0 = *(*(*(*(*CGlobals::iHks.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    ih1 = *(*(*(*(*CGlobals::iHks.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    ih2 = *(*(*(*(*CGlobals::iHks.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*Hk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += co * h0 - si * ih0;
                                                    (*Hk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += si * h0 + co * ih0;
                                                    (*Hk.offset(
                                                        ((CGlobals::MatDim + Bnum + j)
                                                            * CGlobals::MatDim2
                                                            + CGlobals::MatDim
                                                            + Anum
                                                            + i)
                                                            as isize,
                                                    ))
                                                    .r += co * h1 - si * ih1;
                                                    (*Hk.offset(
                                                        ((CGlobals::MatDim + Bnum + j)
                                                            * CGlobals::MatDim2
                                                            + CGlobals::MatDim
                                                            + Anum
                                                            + i)
                                                            as isize,
                                                    ))
                                                    .i += si * h1 + co * ih1;
                                                    (*Hk.offset(
                                                        ((CGlobals::MatDim + Bnum + j)
                                                            * CGlobals::MatDim2
                                                            + Anum
                                                            + i)
                                                            as isize,
                                                    ))
                                                    .r += co * h2 - si * (h3 + ih2);
                                                    (*Hk.offset(
                                                        ((CGlobals::MatDim + Bnum + j)
                                                            * CGlobals::MatDim2
                                                            + Anum
                                                            + i)
                                                            as isize,
                                                    ))
                                                    .i += si * h2 + co * (h3 + ih2);
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*Sk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += s * co;
                                                    (*Sk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim2 + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += s * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_20805: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim {
            'port_c_scope_20809: {
                'port_c_scope_20810: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::MatDim {
                        'port_c_scope_20814: {
                            (*Hk.offset((i * CGlobals::MatDim2 + CGlobals::MatDim + j) as isize))
                                .r = (*Hk
                                .offset(((CGlobals::MatDim + j) * CGlobals::MatDim2 + i) as isize))
                            .r;
                            (*Hk.offset((i * CGlobals::MatDim2 + CGlobals::MatDim + j) as isize))
                                .i = -(*Hk
                                .offset(((CGlobals::MatDim + j) * CGlobals::MatDim2 + i) as isize))
                            .i;
                            *Sk.offset(
                                ((CGlobals::MatDim + j) * CGlobals::MatDim2 + CGlobals::MatDim + i)
                                    as isize,
                            ) = *Sk.offset((j * CGlobals::MatDim2 + i) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
pub unsafe extern "C" fn lapack_zhegvx(
    mut N: ::core::ffi::c_int,
    mut A: *mut dcomplex,
    mut B: *mut dcomplex,
    mut Z: *mut dcomplex,
    mut W: *mut ::core::ffi::c_double,
) {
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut ITYPE: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut LDA: ::core::ffi::c_int = 0;
    let mut LDB: ::core::ffi::c_int = 0;
    let mut LDZ: ::core::ffi::c_int = 0;
    let mut IL: ::core::ffi::c_int = 0;
    let mut IU: ::core::ffi::c_int = 0;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut IFAIL: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut M: ::core::ffi::c_int = 0;
    let mut INFO: ::core::ffi::c_int = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-14f64;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    ITYPE = 1 as ::core::ffi::c_int;
    LDA = N;
    LDB = N;
    LDZ = N;
    IL = 1 as ::core::ffi::c_int;
    IU = N;
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc(
        (::core::mem::size_of::<dcomplex>() as ::core::ffi::c_ulong)
            .wrapping_mul(LWORK as ::core::ffi::c_ulong),
    ) as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(7 as ::core::ffi::c_ulong)
            .wrapping_mul(N as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(5 as ::core::ffi::c_ulong)
            .wrapping_mul(N as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    IFAIL = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(N as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    zhegvx_(
        &raw mut ITYPE,
        JOBZ,
        RANGE,
        UPLO,
        &raw mut N,
        A,
        &raw mut LDA,
        B,
        &raw mut LDB,
        &raw mut VL,
        &raw mut VU,
        &raw mut IL,
        &raw mut IU,
        &raw mut ABSTOL,
        &raw mut M,
        W,
        Z,
        &raw mut LDZ,
        WORK,
        &raw mut LWORK,
        RWORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(IFAIL as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn allocate_free_arrays(mut mode: *mut ::core::ffi::c_char) {
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    if strcasecmp(
        mode,
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12751: {
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
                    .wrapping_mul(
                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong,
                    ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MatDim = 0 as ::core::ffi::c_int;
            'port_c_scope_12887: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_13134: {
                        *CGlobals::MP.offset(GA_AN as isize) = CGlobals::MatDim;
                        CGlobals::MatDim += *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                    }
                    GA_AN += 1;
                }
            }
            CGlobals::MatDim2 = 2 as ::core::ffi::c_int * CGlobals::MatDim;
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_12951: {
                    CGlobals::No[0 as ::core::ffi::c_int as usize] =
                        CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
                    CGlobals::No[1 as ::core::ffi::c_int as usize] =
                        CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
                    CGlobals::Nuo[0 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[0 as ::core::ffi::c_int as usize];
                    CGlobals::Nuo[1 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[1 as ::core::ffi::c_int as usize];
                }
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_12954: {
                    CGlobals::No[0 as ::core::ffi::c_int as usize] = (CGlobals::Valence_Electrons
                        + 2 as ::core::ffi::c_int
                            * floor(CGlobals::Total_SpinS + 1.0e-4f64) as ::core::ffi::c_int)
                        / 2 as ::core::ffi::c_int;
                    CGlobals::No[1 as ::core::ffi::c_int as usize] = (CGlobals::Valence_Electrons
                        - 2 as ::core::ffi::c_int
                            * floor(CGlobals::Total_SpinS + 1.0e-4f64) as ::core::ffi::c_int)
                        / 2 as ::core::ffi::c_int;
                    CGlobals::Nuo[0 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[0 as ::core::ffi::c_int as usize];
                    CGlobals::Nuo[1 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[1 as ::core::ffi::c_int as usize];
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_12957: {
                    CGlobals::No[0 as ::core::ffi::c_int as usize] = CGlobals::Valence_Electrons;
                    CGlobals::No[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
                    CGlobals::Nuo[0 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim2 - CGlobals::No[0 as ::core::ffi::c_int as usize];
                    CGlobals::Nuo[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
                }
            }
            if CGlobals::No[0 as ::core::ffi::c_int as usize]
                < CGlobals::No[1 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_12922: {
                    CGlobals::Nomax = CGlobals::No[1 as ::core::ffi::c_int as usize];
                }
            } else {
                'port_c_scope_12923: {
                    CGlobals::Nomax = CGlobals::No[0 as ::core::ffi::c_int as usize];
                }
            }
            if CGlobals::Nuo[0 as ::core::ffi::c_int as usize]
                < CGlobals::Nuo[1 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_12893: {
                    CGlobals::Nuomax = CGlobals::Nuo[1 as ::core::ffi::c_int as usize];
                }
            } else {
                'port_c_scope_12894: {
                    CGlobals::Nuomax = CGlobals::Nuo[0 as ::core::ffi::c_int as usize];
                }
            }
        }
    } else if strcasecmp(mode, b"free\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12754: {
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids1 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids2 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids3 as *mut ::core::ffi::c_void);
            free(CGlobals::T_k_op as *mut ::core::ffi::c_void);
            free(CGlobals::TK2i as *mut ::core::ffi::c_void);
            free(CGlobals::TK2j as *mut ::core::ffi::c_void);
            free(CGlobals::TK2k as *mut ::core::ffi::c_void);
            'port_c_scope_12763: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Nk1 {
                    'port_c_scope_12774: {
                        'port_c_scope_12775: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Nk2 {
                                'port_c_scope_12791: {
                                    free(*(*CGlobals::k_op.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::k_op.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::k_op as *mut ::core::ffi::c_void);
        }
    }
}
pub unsafe extern "C" fn Cross_Product(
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
pub unsafe extern "C" fn Dot_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut sum: ::core::ffi::c_double = 0.;
    sum = *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize)
        + *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize)
        + *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    return sum;
}
pub unsafe extern "C" fn Set_Kpoints() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    CGlobals::k_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::Nk1 as ::core::ffi::c_ulong),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_9404: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_10058: {
                let fresh0 = &raw mut *CGlobals::k_op.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
                        .wrapping_mul(CGlobals::Nk2 as ::core::ffi::c_ulong),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_10060: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_10064: {
                            let fresh1 =
                                &raw mut *(*CGlobals::k_op.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>()
                                    as ::core::ffi::c_ulong)
                                    .wrapping_mul(CGlobals::Nk3 as ::core::ffi::c_ulong),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_9405: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_10003: {
                'port_c_scope_10004: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_10008: {
                            'port_c_scope_10009: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_10013: {
                                        *(*(*CGlobals::k_op.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize) = -(999 as ::core::ffi::c_int);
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
    'port_c_scope_9406: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_9767: {
                'port_c_scope_9768: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_9772: {
                            'port_c_scope_9773: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_9777: {
                                        if *(*(*CGlobals::k_op.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize)
                                            == -(999 as ::core::ffi::c_int)
                                        {
                                            'port_c_scope_9780: {
                                                if i == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * i == CGlobals::Nk1
                                                {
                                                    'port_c_scope_9934: {
                                                        ii = i;
                                                    }
                                                } else {
                                                    'port_c_scope_9935: {
                                                        ii = CGlobals::Nk1 - i;
                                                    }
                                                }
                                                if j == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * j == CGlobals::Nk2
                                                {
                                                    'port_c_scope_9907: {
                                                        ij = j;
                                                    }
                                                } else {
                                                    'port_c_scope_9908: {
                                                        ij = CGlobals::Nk2 - j;
                                                    }
                                                }
                                                if k == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * k == CGlobals::Nk3
                                                {
                                                    'port_c_scope_9880: {
                                                        ik = k;
                                                    }
                                                } else {
                                                    'port_c_scope_9881: {
                                                        ik = CGlobals::Nk3 - k;
                                                    }
                                                }
                                                if (i == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * i == CGlobals::Nk1)
                                                    && (j == 0 as ::core::ffi::c_int
                                                        || 2 as ::core::ffi::c_int * j
                                                            == CGlobals::Nk2)
                                                    && (k == 0 as ::core::ffi::c_int
                                                        || 2 as ::core::ffi::c_int * k
                                                            == CGlobals::Nk3)
                                                {
                                                    'port_c_scope_9786: {
                                                        *(*(*CGlobals::k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_9787: {
                                                        *(*(*CGlobals::k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) =
                                                            1 as ::core::ffi::c_int;
                                                        *(*(*CGlobals::k_op.offset(ii as isize))
                                                            .offset(ij as isize))
                                                        .offset(ik as isize) =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                }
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
    CGlobals::T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_9408: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_9705: {
                'port_c_scope_9706: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_9710: {
                            'port_c_scope_9711: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_9715: {
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*CGlobals::k_op.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize)
                                        {
                                            'port_c_scope_9718: {
                                                CGlobals::T_knum += 1;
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
    CGlobals::T_KGrids1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::T_knum as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_KGrids2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::T_knum as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_KGrids3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::T_knum as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_k_op = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::T_knum as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    CGlobals::TK2i = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::T_knum as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    CGlobals::TK2j = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::T_knum as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    CGlobals::TK2k = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(CGlobals::T_knum as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    CGlobals::T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_9417: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_9449: {
                k1 = i as ::core::ffi::c_double / CGlobals::Nk1 as ::core::ffi::c_double;
                'port_c_scope_9451: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_9455: {
                            k2 =
                                j as ::core::ffi::c_double / CGlobals::Nk2 as ::core::ffi::c_double;
                            'port_c_scope_9457: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_9461: {
                                        k3 = k as ::core::ffi::c_double
                                            / CGlobals::Nk3 as ::core::ffi::c_double;
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*CGlobals::k_op.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize)
                                        {
                                            'port_c_scope_9465: {
                                                *CGlobals::T_KGrids1
                                                    .offset(CGlobals::T_knum as isize) = k1;
                                                *CGlobals::T_KGrids2
                                                    .offset(CGlobals::T_knum as isize) = k2;
                                                *CGlobals::T_KGrids3
                                                    .offset(CGlobals::T_knum as isize) = k3;
                                                *CGlobals::T_k_op
                                                    .offset(CGlobals::T_knum as isize) =
                                                    *(*(*CGlobals::k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize);
                                                *CGlobals::TK2i.offset(CGlobals::T_knum as isize) =
                                                    i;
                                                *CGlobals::TK2j.offset(CGlobals::T_knum as isize) =
                                                    j;
                                                *CGlobals::TK2k.offset(CGlobals::T_knum as isize) =
                                                    k;
                                                CGlobals::T_knum += 1;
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
    CGlobals::tweight = 0.0f64;
    'port_c_scope_9419: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < CGlobals::T_knum {
            'port_c_scope_9423: {
                CGlobals::tweight +=
                    *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
            }
            kloop += 1;
        }
    };
}
pub unsafe extern "C" fn Calc_Inverse(
    mut n: ::core::ffi::c_int,
    mut A: *mut ::core::ffi::c_double,
) {
    let mut info: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    lwork = 8 as ::core::ffi::c_int * n;
    ipiv = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(n as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    work = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as ::core::ffi::c_ulong)
            .wrapping_mul(lwork as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_double;
    dgetrf_(&raw mut n, &raw mut n, A, &raw mut n, ipiv, &raw mut info);
    dgetri_(
        &raw mut n,
        A,
        &raw mut n,
        ipiv,
        work,
        &raw mut lwork,
        &raw mut info,
    );
    free(ipiv as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Cdiv(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    let mut r: ::core::ffi::c_double = 0.;
    let mut den: ::core::ffi::c_double = 0.;
    if fabs(b.r) >= fabs(b.i) {
        'port_c_scope_7365: {
            r = b.i / b.r;
            den = b.r + r * b.i;
            c.r = (a.r + r * a.i) / den;
            c.i = (a.i - r * a.r) / den;
        }
    } else {
        'port_c_scope_7366: {
            r = b.r / b.i;
            den = b.i + r * b.r;
            c.r = (a.r * r + a.i) / den;
            c.i = (a.i * r - a.r) / den;
        }
    }
    return c;
}
pub unsafe extern "C" fn Cmul(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r * b.r - a.i * b.i;
    c.i = a.i * b.r + a.r * b.i;
    return c;
}
pub unsafe extern "C" fn Cadd(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r + b.r;
    c.i = a.i + b.i;
    return c;
}
pub unsafe extern "C" fn Csub(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r - b.r;
    c.i = a.i - b.i;
    return c;
}
pub unsafe extern "C" fn remove_one_and_get_pmq(
    mut p: ::core::ffi::c_int,
    mut m: ::core::ffi::c_int,
    mut q: ::core::ffi::c_int,
    mut s: ::core::ffi::c_int,
    mut p2: *mut ::core::ffi::c_int,
    mut m2: *mut ::core::ffi::c_int,
    mut q2: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut list_pm: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut count_pm: ::core::ffi::c_int = 0;
    let mut entry_q: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
    let mut new_p: ::core::ffi::c_int = 0;
    let mut new_m: ::core::ffi::c_int = 0;
    let mut read_pos: ::core::ffi::c_int = 0;
    let mut symbol_exists: ::core::ffi::c_int = 0;
    let mut removed_once: ::core::ffi::c_int = 0;
    let mut reduced: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut write_pos: ::core::ffi::c_int = 0;
    let mut list_new: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut count_new: ::core::ffi::c_int = 0;
    let mut new_q: ::core::ffi::c_int = 0;
    if p2 == NULL.cast::<::core::ffi::c_int>()
        || m2 == NULL.cast::<::core::ffi::c_int>()
        || q2 == NULL.cast::<::core::ffi::c_int>()
    {
        return 0 as ::core::ffi::c_int;
    }
    *p2 = -(1 as ::core::ffi::c_int);
    *m2 = -(1 as ::core::ffi::c_int);
    *q2 = -(1 as ::core::ffi::c_int);
    if p <= 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if m < 0 as ::core::ffi::c_int || m > p {
        return 0 as ::core::ffi::c_int;
    }
    if q < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if s < 0 as ::core::ffi::c_int || s > 5 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    list_pm = NULL.cast::<*mut ::core::ffi::c_int>();
    count_pm = 0 as ::core::ffi::c_int;
    if init_irreducible_components_pm(p, m, &raw mut list_pm, &raw mut count_pm) == 0 {
        'port_c_scope_11793: {
            return 0 as ::core::ffi::c_int;
        }
    }
    if q >= count_pm {
        'port_c_scope_11777: {
            free_list_2d(list_pm, count_pm);
            return 0 as ::core::ffi::c_int;
        }
    }
    entry_q = *list_pm.offset(q as isize);
    symbol_exists = 0 as ::core::ffi::c_int;
    'port_c_scope_10162: {
        read_pos = 0 as ::core::ffi::c_int;
        while read_pos < p {
            if *entry_q.offset(read_pos as isize) == s {
                symbol_exists = 1 as ::core::ffi::c_int;
                break;
            } else {
                read_pos += 1;
            }
        }
    }
    if symbol_exists == 0 {
        'port_c_scope_11722: {
            free_list_2d(list_pm, count_pm);
            return 0 as ::core::ffi::c_int;
        }
    }
    new_p = p - 1 as ::core::ffi::c_int;
    if s < 3 as ::core::ffi::c_int {
        'port_c_scope_11682: {
            new_m = m - 1 as ::core::ffi::c_int;
            if new_m < 0 as ::core::ffi::c_int {
                'port_c_scope_11692: {
                    free_list_2d(list_pm, count_pm);
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    } else {
        'port_c_scope_11683: {
            new_m = m;
        }
    }
    reduced = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(new_p as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    if reduced == NULL.cast::<::core::ffi::c_int>() {
        'port_c_scope_11653: {
            free_list_2d(list_pm, count_pm);
            return 0 as ::core::ffi::c_int;
        }
    }
    write_pos = 0 as ::core::ffi::c_int;
    removed_once = 0 as ::core::ffi::c_int;
    'port_c_scope_10170: {
        read_pos = 0 as ::core::ffi::c_int;
        while read_pos < p {
            'port_c_scope_11598: {
                let mut v: ::core::ffi::c_int = *entry_q.offset(read_pos as isize);
                if removed_once == 0 && v == s {
                    removed_once = 1 as ::core::ffi::c_int;
                } else {
                    *reduced.offset(write_pos as isize) = v;
                    write_pos += 1;
                }
            }
            read_pos += 1;
        }
    }
    if write_pos != new_p {
        'port_c_scope_11572: {
            free(reduced as *mut ::core::ffi::c_void);
            free_list_2d(list_pm, count_pm);
            return 0 as ::core::ffi::c_int;
        }
    }
    list_new = NULL.cast::<*mut ::core::ffi::c_int>();
    count_new = 0 as ::core::ffi::c_int;
    if init_irreducible_components_pm(new_p, new_m, &raw mut list_new, &raw mut count_new) == 0 {
        'port_c_scope_10797: {
            free(reduced as *mut ::core::ffi::c_void);
            free_list_2d(list_pm, count_pm);
            return 0 as ::core::ffi::c_int;
        }
    }
    new_q = map_to_irreducible_pm(new_p, new_m, reduced, list_new, count_new);
    free(reduced as *mut ::core::ffi::c_void);
    free_list_2d(list_pm, count_pm);
    free_list_2d(list_new, count_new);
    if new_q < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    *p2 = new_p;
    *m2 = new_m;
    *q2 = new_q;
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn cmp_int(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut x: ::core::ffi::c_int = *(a as *const ::core::ffi::c_int);
    let mut y: ::core::ffi::c_int = *(b as *const ::core::ffi::c_int);
    return (x > y) as ::core::ffi::c_int - (x < y) as ::core::ffi::c_int;
}
unsafe extern "C" fn comp_name(mut v: ::core::ffi::c_int) -> *const ::core::ffi::c_char {
    static mut names: [*const ::core::ffi::c_char; 6] = [
        b"x\0" as *const u8 as *const ::core::ffi::c_char,
        b"y\0" as *const u8 as *const ::core::ffi::c_char,
        b"z\0" as *const u8 as *const ::core::ffi::c_char,
        b"x*\0" as *const u8 as *const ::core::ffi::c_char,
        b"y*\0" as *const u8 as *const ::core::ffi::c_char,
        b"z*\0" as *const u8 as *const ::core::ffi::c_char,
    ];
    if v < 0 as ::core::ffi::c_int || v > 5 as ::core::ffi::c_int {
        return b"?\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return names[v as usize];
}
unsafe extern "C" fn print_entry_raw(mut e: *const ::core::ffi::c_int, mut p: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_11944: {
        i = 0 as ::core::ffi::c_int;
        while i < p {
            'port_c_scope_11948: {
                printf(
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    comp_name(*e.offset(i as isize)),
                );
                if i != p - 1 as ::core::ffi::c_int {
                    printf(b" \0" as *const u8 as *const ::core::ffi::c_char);
                }
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn free_list_2d(
    mut list: *mut *mut ::core::ffi::c_int,
    mut count: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    if list.is_null() {
        return;
    }
    'port_c_scope_10230: {
        i = 0 as ::core::ffi::c_int;
        while i < count {
            free(*list.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(list as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn equal_indices(
    mut a: *const ::core::ffi::c_int,
    mut b: *const ::core::ffi::c_int,
    mut p: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_10443: {
        i = 0 as ::core::ffi::c_int;
        while i < p {
            'port_c_scope_10449: {
                if *a.offset(i as isize) != *b.offset(i as isize) {
                    return 0 as ::core::ffi::c_int;
                }
            }
            i += 1;
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn gen_axis_multisets_rec(
    mut len: ::core::ffi::c_int,
    mut depth: ::core::ffi::c_int,
    mut start_axis: ::core::ffi::c_int,
    mut buffer: *mut ::core::ffi::c_int,
    mut out_list: *mut *mut *mut ::core::ffi::c_int,
    mut out_count: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    if depth == len {
        'port_c_scope_11284: {
            let mut entry: *mut ::core::ffi::c_int = NULL.cast::<::core::ffi::c_int>();
            if len > 0 as ::core::ffi::c_int {
                'port_c_scope_11363: {
                    entry = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
                            .wrapping_mul(len as ::core::ffi::c_ulong),
                    ) as *mut ::core::ffi::c_int;
                    if entry.is_null() {
                        return 0 as ::core::ffi::c_int;
                    }
                    'port_c_scope_11366: {
                        i = 0 as ::core::ffi::c_int;
                        while i < len {
                            *entry.offset(i as isize) = *buffer.offset(i as isize);
                            i += 1;
                        }
                    }
                }
            }
            let mut new_list: *mut *mut ::core::ffi::c_int = realloc(
                *out_list as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
                    .wrapping_mul((*out_count + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
            )
                as *mut *mut ::core::ffi::c_int;
            if new_list.is_null() {
                'port_c_scope_11350: {
                    free(entry as *mut ::core::ffi::c_void);
                    return 0 as ::core::ffi::c_int;
                }
            }
            *out_list = new_list;
            let fresh7 = &raw mut *(*out_list).offset(*out_count as isize);
            *fresh7 = entry;
            *out_count += 1;
            return 1 as ::core::ffi::c_int;
        }
    }
    let mut a: ::core::ffi::c_int = 0;
    'port_c_scope_11237: {
        a = start_axis;
        while a < 3 as ::core::ffi::c_int {
            'port_c_scope_11243: {
                *buffer.offset(depth as isize) = a;
                if gen_axis_multisets_rec(
                    len,
                    depth + 1 as ::core::ffi::c_int,
                    a,
                    buffer,
                    out_list,
                    out_count,
                ) == 0
                {
                    return 0 as ::core::ffi::c_int;
                }
            }
            a += 1;
        }
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn gen_axis_multisets(
    mut len: ::core::ffi::c_int,
    mut out_list: *mut *mut *mut ::core::ffi::c_int,
    mut out_count: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    *out_list = NULL.cast::<*mut ::core::ffi::c_int>();
    *out_count = 0 as ::core::ffi::c_int;
    if len < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if len == 0 as ::core::ffi::c_int {
        'port_c_scope_11458: {
            let mut list: *mut *mut ::core::ffi::c_int =
                malloc(::core::mem::size_of::<*mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
                    as *mut *mut ::core::ffi::c_int;
            if list.is_null() {
                return 0 as ::core::ffi::c_int;
            }
            let fresh6 = &raw mut *list.offset(0 as ::core::ffi::c_int as isize);
            *fresh6 = NULL.cast::<::core::ffi::c_int>();
            *out_list = list;
            *out_count = 1 as ::core::ffi::c_int;
            return 1 as ::core::ffi::c_int;
        }
    }
    let mut buffer: *mut ::core::ffi::c_int = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(len as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    if buffer.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    let mut ok: ::core::ffi::c_int = gen_axis_multisets_rec(
        len,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        buffer,
        out_list,
        out_count,
    );
    free(buffer as *mut ::core::ffi::c_void);
    if ok == 0 {
        'port_c_scope_11416: {
            free_list_2d(*out_list, *out_count);
            *out_list = NULL.cast::<*mut ::core::ffi::c_int>();
            *out_count = 0 as ::core::ffi::c_int;
        }
    }
    return ok;
}
pub unsafe extern "C" fn init_irreducible_components_pm(
    mut p: ::core::ffi::c_int,
    mut m: ::core::ffi::c_int,
    mut out_list: *mut *mut *mut ::core::ffi::c_int,
    mut out_count: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    *out_list = NULL.cast::<*mut ::core::ffi::c_int>();
    *out_count = 0 as ::core::ffi::c_int;
    if p < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_int;
    }
    if m < 0 as ::core::ffi::c_int || m > p {
        return 0 as ::core::ffi::c_int;
    }
    let n_ns: ::core::ffi::c_int = m;
    let n_st: ::core::ffi::c_int = p - m;
    let mut ns_list: *mut *mut ::core::ffi::c_int = NULL.cast::<*mut ::core::ffi::c_int>();
    let mut st_list: *mut *mut ::core::ffi::c_int = NULL.cast::<*mut ::core::ffi::c_int>();
    let mut ns_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut st_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if gen_axis_multisets(n_ns, &raw mut ns_list, &raw mut ns_count) == 0 {
        return 0 as ::core::ffi::c_int;
    }
    if gen_axis_multisets(n_st, &raw mut st_list, &raw mut st_count) == 0 {
        'port_c_scope_11159: {
            free_list_2d(ns_list, ns_count);
            return 0 as ::core::ffi::c_int;
        }
    }
    let mut total: ::core::ffi::c_longlong =
        ns_count as ::core::ffi::c_longlong * st_count as ::core::ffi::c_longlong;
    if total <= 0 as ::core::ffi::c_longlong {
        'port_c_scope_11135: {
            free_list_2d(ns_list, ns_count);
            free_list_2d(st_list, st_count);
            return 0 as ::core::ffi::c_int;
        }
    }
    let mut list: *mut *mut ::core::ffi::c_int = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(total as ::core::ffi::c_ulong),
    ) as *mut *mut ::core::ffi::c_int;
    if list.is_null() {
        'port_c_scope_11113: {
            free_list_2d(ns_list, ns_count);
            free_list_2d(st_list, st_count);
            return 0 as ::core::ffi::c_int;
        }
    }
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_longlong = 0 as ::core::ffi::c_longlong;
    'port_c_scope_10851: {
        i = 0 as ::core::ffi::c_int;
        while i < ns_count {
            'port_c_scope_10923: {
                'port_c_scope_10924: {
                    j = 0 as ::core::ffi::c_int;
                    while j < st_count {
                        'port_c_scope_10928: {
                            let mut entry: *mut ::core::ffi::c_int = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>()
                                    as ::core::ffi::c_ulong)
                                    .wrapping_mul(p as ::core::ffi::c_ulong),
                            )
                                as *mut ::core::ffi::c_int;
                            if entry.is_null() {
                                'port_c_scope_11042: {
                                    let mut t: ::core::ffi::c_longlong = 0;
                                    'port_c_scope_11044: {
                                        t = 0 as ::core::ffi::c_longlong;
                                        while t < k {
                                            free(*list.offset(t as isize)
                                                as *mut ::core::ffi::c_void);
                                            t += 1;
                                        }
                                    }
                                    free(list as *mut ::core::ffi::c_void);
                                    free_list_2d(ns_list, ns_count);
                                    free_list_2d(st_list, st_count);
                                    return 0 as ::core::ffi::c_int;
                                }
                            }
                            let mut t: ::core::ffi::c_int = 0;
                            'port_c_scope_10932: {
                                t = 0 as ::core::ffi::c_int;
                                while t < n_ns {
                                    *entry.offset(t as isize) = if n_ns > 0 as ::core::ffi::c_int {
                                        *(*ns_list.offset(i as isize)).offset(t as isize)
                                    } else {
                                        0 as ::core::ffi::c_int
                                    };
                                    t += 1;
                                }
                            }
                            'port_c_scope_10933: {
                                t = 0 as ::core::ffi::c_int;
                                while t < n_st {
                                    *entry.offset((n_ns + t) as isize) =
                                        (if n_st > 0 as ::core::ffi::c_int {
                                            *(*st_list.offset(j as isize)).offset(t as isize)
                                        } else {
                                            0 as ::core::ffi::c_int
                                        }) + 3 as ::core::ffi::c_int;
                                    t += 1;
                                }
                            }
                            let fresh4 = k;
                            k = k + 1;
                            let fresh5 = &raw mut *list.offset(fresh4 as isize);
                            *fresh5 = entry;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *out_list = list;
    *out_count = k as ::core::ffi::c_int;
    free_list_2d(ns_list, ns_count);
    free_list_2d(st_list, st_count);
    return 1 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn map_to_irreducible_pm(
    mut p: ::core::ffi::c_int,
    mut m: ::core::ffi::c_int,
    mut idx: *const ::core::ffi::c_int,
    mut ind_list: *mut *mut ::core::ffi::c_int,
    mut ind_count: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let n_ns: ::core::ffi::c_int = m;
    let n_st: ::core::ffi::c_int = p - m;
    let mut ns: *mut ::core::ffi::c_int = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong).wrapping_mul(
            (if n_ns > 0 as ::core::ffi::c_int {
                n_ns
            } else {
                1 as ::core::ffi::c_int
            }) as ::core::ffi::c_ulong,
        ),
    ) as *mut ::core::ffi::c_int;
    let mut st: *mut ::core::ffi::c_int = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong).wrapping_mul(
            (if n_st > 0 as ::core::ffi::c_int {
                n_st
            } else {
                1 as ::core::ffi::c_int
            }) as ::core::ffi::c_ulong,
        ),
    ) as *mut ::core::ffi::c_int;
    if ns.is_null() || st.is_null() {
        'port_c_scope_10772: {
            free(ns as *mut ::core::ffi::c_void);
            free(st as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
    }
    let mut ns_k: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut st_k: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_10314: {
        i = 0 as ::core::ffi::c_int;
        while i < p {
            'port_c_scope_10651: {
                let mut v: ::core::ffi::c_int = *idx.offset(i as isize);
                if v < 0 as ::core::ffi::c_int || v > 5 as ::core::ffi::c_int {
                    'port_c_scope_10737: {
                        free(ns as *mut ::core::ffi::c_void);
                        free(st as *mut ::core::ffi::c_void);
                        return -(1 as ::core::ffi::c_int);
                    }
                }
                if v >= 3 as ::core::ffi::c_int {
                    'port_c_scope_10656: {
                        if st_k >= n_st {
                            'port_c_scope_10711: {
                                free(ns as *mut ::core::ffi::c_void);
                                free(st as *mut ::core::ffi::c_void);
                                return -(1 as ::core::ffi::c_int);
                            }
                        }
                        let fresh2 = st_k;
                        st_k = st_k + 1;
                        *st.offset(fresh2 as isize) = v - 3 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_10657: {
                        if ns_k >= n_ns {
                            'port_c_scope_10676: {
                                free(ns as *mut ::core::ffi::c_void);
                                free(st as *mut ::core::ffi::c_void);
                                return -(1 as ::core::ffi::c_int);
                            }
                        }
                        let fresh3 = ns_k;
                        ns_k = ns_k + 1;
                        *ns.offset(fresh3 as isize) = v;
                    }
                }
            }
            i += 1;
        }
    }
    if ns_k != n_ns || st_k != n_st {
        'port_c_scope_10616: {
            free(ns as *mut ::core::ffi::c_void);
            free(st as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
    }
    qsort(
        ns as *mut ::core::ffi::c_void,
        n_ns as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    qsort(
        st as *mut ::core::ffi::c_void,
        n_st as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        Some(
            cmp_int
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    let mut canon: *mut ::core::ffi::c_int = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(p as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    if canon.is_null() {
        'port_c_scope_10537: {
            free(ns as *mut ::core::ffi::c_void);
            free(st as *mut ::core::ffi::c_void);
            return -(1 as ::core::ffi::c_int);
        }
    }
    'port_c_scope_10320: {
        i = 0 as ::core::ffi::c_int;
        while i < n_ns {
            *canon.offset(i as isize) = *ns.offset(i as isize);
            i += 1;
        }
    }
    'port_c_scope_10321: {
        i = 0 as ::core::ffi::c_int;
        while i < n_st {
            *canon.offset((n_ns + i) as isize) = *st.offset(i as isize) + 3 as ::core::ffi::c_int;
            i += 1;
        }
    }
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    'port_c_scope_10323: {
        i = 0 as ::core::ffi::c_int;
        while i < ind_count {
            if equal_indices(canon, *ind_list.offset(i as isize), p) != 0 {
                result = i;
                break;
            } else {
                i += 1;
            }
        }
    }
    free(ns as *mut ::core::ffi::c_void);
    free(st as *mut ::core::ffi::c_void);
    free(canon as *mut ::core::ffi::c_void);
    return result;
}
pub unsafe extern "C" fn test() -> ::core::ffi::c_int {
    'port_c_scope_11991: {
        let mut p: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
        let mut m: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
        let mut list: *mut *mut ::core::ffi::c_int = NULL.cast::<*mut ::core::ffi::c_int>();
        let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if init_irreducible_components_pm(p, m, &raw mut list, &raw mut count) == 0 {
            'port_c_scope_12316: {
                fprintf(
                    CGlobals::stderr,
                    b"Failed to build irreducible list for p=%d,m=%d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    p,
                    m,
                );
                return 1 as ::core::ffi::c_int;
            }
        }
        printf(
            b"=== irreducible list (Table order) for p=%d, m=%d ===\n\0" as *const u8
                as *const ::core::ffi::c_char,
            p,
            m,
        );
        printf(
            b"count = %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            count,
        );
        let mut i: ::core::ffi::c_int = 0;
        'port_c_scope_12145: {
            i = 0 as ::core::ffi::c_int;
            while i < count {
                'port_c_scope_12261: {
                    printf(b"%2d: \0" as *const u8 as *const ::core::ffi::c_char, i);
                    print_entry_raw(*list.offset(i as isize), p);
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
                i += 1;
            }
        }
        'port_c_scope_12146: {
            let mut idx1: [::core::ffi::c_int; 2] =
                [0 as ::core::ffi::c_int, 4 as ::core::ffi::c_int];
            let mut k1: ::core::ffi::c_int =
                map_to_irreducible_pm(p, m, &raw mut idx1 as *mut ::core::ffi::c_int, list, count);
            printf(
                b"\nmap idx {x, y*} -> %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                k1,
            );
            let mut idx2: [::core::ffi::c_int; 2] =
                [4 as ::core::ffi::c_int, 0 as ::core::ffi::c_int];
            let mut k2: ::core::ffi::c_int =
                map_to_irreducible_pm(p, m, &raw mut idx2 as *mut ::core::ffi::c_int, list, count);
            printf(
                b"map idx {y*, x} -> %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                k2,
            );
            let mut idx3: [::core::ffi::c_int; 2] =
                [1 as ::core::ffi::c_int, 3 as ::core::ffi::c_int];
            let mut k3: ::core::ffi::c_int =
                map_to_irreducible_pm(p, m, &raw mut idx3 as *mut ::core::ffi::c_int, list, count);
            printf(
                b"map idx {y, x*} -> %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                k3,
            );
        }
        free_list_2d(list, count);
    }
    'port_c_scope_11992: {
        let mut p: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
        let mut m: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
        let mut list: *mut *mut ::core::ffi::c_int = NULL.cast::<*mut ::core::ffi::c_int>();
        let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        if init_irreducible_components_pm(p, m, &raw mut list, &raw mut count) == 0 {
            'port_c_scope_12110: {
                fprintf(
                    CGlobals::stderr,
                    b"Failed to build irreducible list for p=%d,m=%d\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    p,
                    m,
                );
                return 1 as ::core::ffi::c_int;
            }
        }
        printf(
            b"\n=== irreducible list (Table order) for p=%d, m=%d ===\n\0" as *const u8
                as *const ::core::ffi::c_char,
            p,
            m,
        );
        printf(
            b"count = %d\n\0" as *const u8 as *const ::core::ffi::c_char,
            count,
        );
        let mut show: ::core::ffi::c_int = if count < 24 as ::core::ffi::c_int {
            count
        } else {
            24 as ::core::ffi::c_int
        };
        let mut i: ::core::ffi::c_int = 0;
        'port_c_scope_12003: {
            i = 0 as ::core::ffi::c_int;
            while i < show {
                'port_c_scope_12050: {
                    printf(b"%2d: \0" as *const u8 as *const ::core::ffi::c_char, i);
                    print_entry_raw(*list.offset(i as isize), p);
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
                i += 1;
            }
        }
        if count > show {
            printf(
                b"... (%d more)\n\0" as *const u8 as *const ::core::ffi::c_char,
                count - show,
            );
        }
        free_list_2d(list, count);
    }
    return 0 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn generate_combinations(
    mut p: ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
    mut depth: ::core::ffi::c_int,
    mut current: *mut ::core::ffi::c_int,
    mut combo_list: *mut *mut *mut ::core::ffi::c_int,
    mut combo_count: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut DIM: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    if depth == p {
        'port_c_scope_12400: {
            *combo_list = realloc(
                *combo_list as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as ::core::ffi::c_ulong)
                    .wrapping_mul((*combo_count + 1 as ::core::ffi::c_int) as ::core::ffi::c_ulong),
            ) as *mut *mut ::core::ffi::c_int;
            let fresh8 = &raw mut *(*combo_list).offset(*combo_count as isize);
            *fresh8 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
                    .wrapping_mul(p as ::core::ffi::c_ulong),
            ) as *mut ::core::ffi::c_int;
            memcpy(
                *(*combo_list).offset(*combo_count as isize) as *mut ::core::ffi::c_void,
                current as *const ::core::ffi::c_void,
                (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
                    .wrapping_mul(p as ::core::ffi::c_ulong),
            );
            *combo_count += 1;
            return;
        }
    }
    'port_c_scope_12353: {
        i = start;
        while i < DIM {
            'port_c_scope_12357: {
                *current.offset(depth as isize) = i;
                generate_combinations(
                    p,
                    i,
                    depth + 1 as ::core::ffi::c_int,
                    current,
                    combo_list,
                    combo_count,
                );
            }
            i += 1;
        }
    };
}
pub unsafe extern "C" fn init_independent_components(
    mut p: ::core::ffi::c_int,
    mut out_list: *mut *mut *mut ::core::ffi::c_int,
    mut out_count: *mut ::core::ffi::c_int,
) {
    let mut buffer: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    *out_count = 0 as ::core::ffi::c_int;
    *out_list = NULL.cast::<*mut ::core::ffi::c_int>();
    buffer = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(p as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    generate_combinations(
        p,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        buffer,
        out_list,
        out_count,
    );
    free(buffer as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn map_to_independent(
    mut p: ::core::ffi::c_int,
    mut idx: *const ::core::ffi::c_int,
    mut ind_list: *mut *mut ::core::ffi::c_int,
    mut ind_count: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut sorted: *mut ::core::ffi::c_int = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as ::core::ffi::c_ulong)
            .wrapping_mul(p as ::core::ffi::c_ulong),
    ) as *mut ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    'port_c_scope_12554: {
        i = 0 as ::core::ffi::c_int;
        while i < p {
            *sorted.offset(i as isize) = *idx.offset(i as isize);
            i += 1;
        }
    }
    'port_c_scope_12555: {
        i = 0 as ::core::ffi::c_int;
        while i < p - 1 as ::core::ffi::c_int {
            'port_c_scope_12619: {
                'port_c_scope_12620: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j < p {
                        'port_c_scope_12624: {
                            if *sorted.offset(i as isize) > *sorted.offset(j as isize) {
                                'port_c_scope_12627: {
                                    let mut tmp: ::core::ffi::c_int = *sorted.offset(i as isize);
                                    *sorted.offset(i as isize) = *sorted.offset(j as isize);
                                    *sorted.offset(j as isize) = tmp;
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
    'port_c_scope_12556: {
        i = 0 as ::core::ffi::c_int;
        while i < ind_count {
            if equal_indices(sorted, *ind_list.offset(i as isize), p) != 0 {
                result = i;
                break;
            } else {
                i += 1;
            }
        }
    }
    free(sorted as *mut ::core::ffi::c_void);
    return result;
}
pub unsafe extern "C" fn sgn(mut nu: ::core::ffi::c_double) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    if nu < 0.0f64 {
        result = -1.0f64;
    } else {
        result = 1.0f64;
    }
    return result;
}
pub unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    *t = omp_get_wtime() as ::core::ffi::c_double;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        ompi_predefined_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_min: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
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
    pub static mut T_knum: ::core::ffi::c_int = 0;
    pub static mut Nk1: ::core::ffi::c_int = 0;
    pub static mut Nk3: ::core::ffi::c_int = 0;
    pub static mut MatDim2: ::core::ffi::c_int = 0;
    pub static mut MatDim: ::core::ffi::c_int = 0;
    pub static mut Nk2: ::core::ffi::c_int = 0;
    pub static mut output_allrange: ::core::ffi::c_int = 0;
    pub static mut MP: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut No: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut Nuo: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut Nomax: ::core::ffi::c_int = 0;
    pub static mut Nuomax: ::core::ffi::c_int = 0;
    pub static mut filename: [::core::ffi::c_char; super::YOUSO10 as usize] =
        [0; super::YOUSO10 as usize];
    pub static mut filepath: [::core::ffi::c_char; super::YOUSO10 as usize] =
        [0; super::YOUSO10 as usize];
    pub static mut TK2k: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut k_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut T_k_op: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut TK2j: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut TK2i: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut tweight: ::core::ffi::c_double = 0.;
    pub static mut T_KGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Egap: [::core::ffi::c_double; 2] = [0.; 2];
    pub static mut Ng: ::core::ffi::c_int = 0;
    pub static mut eta_val: [::core::ffi::c_double; 2] = [0.; 2];
    pub static mut omega_max: ::core::ffi::c_double = 0.;
    pub static mut omega_min: ::core::ffi::c_double = 0.;
    pub static mut scissor: ::core::ffi::c_double = 0.;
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
pub struct ompi_predefined_communicator_t {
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

pub const YOUSO10: ::core::ffi::c_int = 500;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval2 {
    pub tv_sec: ::core::ffi::c_long,
    pub tv_usec: ::core::ffi::c_long,
}

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
