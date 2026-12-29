// Original source: source/TRAN_DFT_Dosout.c.
// /**********************************************************************
//   TRAN_DFT_Dosout.c:
//
//   TRAN_DFT_Dosout.c is a subroutine to calculate density of states
//   of a central region with left and right infinite leads based on
//   a non-equilibrium Green's function method.
//
//   Log of TRAN_DFT_Dosout.c:
//
//      24/July/2008  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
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
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Reduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn TRAN_Calc_CentGreen(
        w: dcomplex,
        nc: ::core::ffi::c_int,
        sigmaL: *mut dcomplex,
        sigmaR: *mut dcomplex,
        HCC: *mut dcomplex,
        SCC: *mut dcomplex,
        GC: *mut dcomplex,
    );
    fn TRAN_Calc_SelfEnergy(
        w: dcomplex,
        ne: ::core::ffi::c_int,
        gr: *mut dcomplex,
        nc: ::core::ffi::c_int,
        hce: *mut dcomplex,
        sce: *mut dcomplex,
        sigma: *mut dcomplex,
    );
    fn TRAN_Calc_Hopping_G(
        w: dcomplex,
        ne: ::core::ffi::c_int,
        nc: ::core::ffi::c_int,
        gs: *mut dcomplex,
        gc: *mut dcomplex,
        hce: *mut dcomplex,
        sce: *mut dcomplex,
        gh: *mut dcomplex,
    );
    fn TRAN_Calc_SurfGreen_direct(
        w: dcomplex,
        n: ::core::ffi::c_int,
        h00: *mut dcomplex,
        h01: *mut dcomplex,
        s00: *mut dcomplex,
        s01: *mut dcomplex,
        iteration_max: ::core::ffi::c_int,
        eps: ::core::ffi::c_double,
        gr: *mut dcomplex,
    );
    fn TRAN_Distribute_Node_Idx(
        Start: ::core::ffi::c_int,
        End: ::core::ffi::c_int,
        numprocs: ::core::ffi::c_int,
        eachiwmax: ::core::ffi::c_int,
        Idxlist: *mut *mut ::core::ffi::c_int,
    );
    fn TRAN_Set_CentOverlap(
        comm1: MPI_Comm,
        job: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
        order_GA: *mut ::core::ffi::c_int,
        H1: *mut *mut ::core::ffi::c_double,
        S1: *mut ::core::ffi::c_double,
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        atomnum: ::core::ffi::c_int,
        Matomnum: ::core::ffi::c_int,
        M2G: *mut ::core::ffi::c_int,
        G2ID: *mut ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        FNAN: *mut ::core::ffi::c_int,
        natn: *mut *mut ::core::ffi::c_int,
        ncn: *mut *mut ::core::ffi::c_int,
        atv_ijk: *mut *mut ::core::ffi::c_int,
    );
    fn TRAN_Set_MP(
        job: ::core::ffi::c_int,
        atomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        NUM: *mut ::core::ffi::c_int,
        MP: *mut ::core::ffi::c_int,
    );
    fn TRAN_Set_SurfOverlap(
        comm1: MPI_Comm,
        position: *mut ::core::ffi::c_char,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
    );
    fn TRAN_Set_Value_double(
        A: *mut dcomplex,
        n: ::core::ffi::c_int,
        a: ::core::ffi::c_double,
        b: ::core::ffi::c_double,
    );
    fn TRAN_Set_CentOverlap_NC(
        comm1: MPI_Comm,
        job: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
        order_GA: *mut ::core::ffi::c_int,
        H1: *mut *mut ::core::ffi::c_double,
        H2: *mut *mut ::core::ffi::c_double,
        S1: *mut ::core::ffi::c_double,
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        atomnum: ::core::ffi::c_int,
        Matomnum: ::core::ffi::c_int,
        M2G: *mut ::core::ffi::c_int,
        G2ID: *mut ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        FNAN: *mut ::core::ffi::c_int,
        natn: *mut *mut ::core::ffi::c_int,
        ncn: *mut *mut ::core::ffi::c_int,
        atv_ijk: *mut *mut ::core::ffi::c_int,
    );
    fn TRAN_Set_SurfOverlap_NC(
        comm1: MPI_Comm,
        position: *mut ::core::ffi::c_char,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn Get_OneD_HS_Col(
        set_flag: ::core::ffi::c_int,
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        My_NZeros: *mut ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Make_Comm_Worlds(
        MPI_Curret_Comm_WD: MPI_Comm,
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
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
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
pub const Shift_K_Point: ::core::ffi::c_double = 1.0e-12f64;
unsafe extern "C" fn TRAN_DFT_Kdependent_NC(
    mut comm1: MPI_Comm,
    mut parallel_mode: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut level_stdout: ::core::ffi::c_int,
    mut iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut k_op: ::core::ffi::c_int,
    mut order_GA: *mut ::core::ffi::c_int,
    mut H1: *mut *mut ::core::ffi::c_double,
    mut H2: *mut *mut ::core::ffi::c_double,
    mut S1: *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut Matomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut M2G: *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut Dos: *mut *mut *mut ::core::ffi::c_float,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP_e: [*mut ::core::ffi::c_int; 2] = [::core::ptr::null_mut::<::core::ffi::c_int>(); 2];
    let mut iw: ::core::ffi::c_int = 0;
    let mut iw_method: ::core::ffi::c_int = 0;
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut w_weight: dcomplex = dcomplex { r: 0., i: 0. };
    let mut GCR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCA: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCL_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCR_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCL_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCR_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut v1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmpr: ::core::ffi::c_double = 0.;
    let mut tmpi: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut direction: ::core::ffi::c_int = 0;
    let mut LB_AN_e: ::core::ffi::c_int = 0;
    let mut GB_AN_e: ::core::ffi::c_int = 0;
    let mut GA_AN_e: ::core::ffi::c_int = 0;
    let mut Rn_e: ::core::ffi::c_int = 0;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut ID: ::core::ffi::c_int = 0;
    let mut iwIdx: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Miwmax: ::core::ffi::c_int = 0;
    let mut Miw: ::core::ffi::c_int = 0;
    let mut iw0: ::core::ffi::c_int = 0;
    let mut r_energy: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut de: ::core::ffi::c_double = 0.;
    Miwmax = CGlobals::tran_dos_energydiv / numprocs + 1 as ::core::ffi::c_int;
    iwIdx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_10156: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_13578: {
                let fresh5 = &raw mut *iwIdx.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Miwmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    TRAN_Distribute_Node_Idx(
        0 as ::core::ffi::c_int,
        CGlobals::tran_dos_energydiv - 1 as ::core::ffi::c_int,
        numprocs,
        Miwmax,
        iwIdx,
    );
    r_energy = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::tran_dos_energydiv as size_t),
    ) as *mut ::core::ffi::c_double;
    de = (CGlobals::tran_dos_energyrange[1 as ::core::ffi::c_int as usize]
        - CGlobals::tran_dos_energyrange[0 as ::core::ffi::c_int as usize])
        / CGlobals::tran_dos_energydiv as ::core::ffi::c_double;
    'port_c_scope_10160: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::tran_dos_energydiv {
            'port_c_scope_13488: {
                *r_energy.offset(i as isize) = CGlobals::tran_dos_energyrange
                    [0 as ::core::ffi::c_int as usize]
                    + de * i as ::core::ffi::c_double
                    + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize];
            }
            i += 1;
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    TRAN_Set_MP(
        1 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut i,
        MP,
    );
    CGlobals::NUM_c = i * 2 as ::core::ffi::c_int;
    MP_e[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::atomnum_e[0 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    TRAN_Set_MP(
        1 as ::core::ffi::c_int,
        CGlobals::atomnum_e[0 as ::core::ffi::c_int as usize],
        CGlobals::WhatSpecies_e[0 as ::core::ffi::c_int as usize],
        CGlobals::Spe_Total_CNO_e[0 as ::core::ffi::c_int as usize],
        &raw mut i,
        MP_e[0 as ::core::ffi::c_int as usize],
    );
    CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] = i * 2 as ::core::ffi::c_int;
    MP_e[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::atomnum_e[1 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    TRAN_Set_MP(
        1 as ::core::ffi::c_int,
        CGlobals::atomnum_e[1 as ::core::ffi::c_int as usize],
        CGlobals::WhatSpecies_e[1 as ::core::ffi::c_int as usize],
        CGlobals::Spe_Total_CNO_e[1 as ::core::ffi::c_int as usize],
        &raw mut i,
        MP_e[1 as ::core::ffi::c_int as usize],
    );
    CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] = i * 2 as ::core::ffi::c_int;
    TRAN_Set_Value_double(
        CGlobals::SCC_nc,
        CGlobals::NUM_c * CGlobals::NUM_c,
        0.0f64,
        0.0f64,
    );
    TRAN_Set_Value_double(
        CGlobals::SCL_nc,
        CGlobals::NUM_c * CGlobals::NUM_e[0 as ::core::ffi::c_int as usize],
        0.0f64,
        0.0f64,
    );
    TRAN_Set_Value_double(
        CGlobals::SCR_nc,
        CGlobals::NUM_c * CGlobals::NUM_e[1 as ::core::ffi::c_int as usize],
        0.0f64,
        0.0f64,
    );
    TRAN_Set_Value_double(
        CGlobals::HCC_nc,
        CGlobals::NUM_c * CGlobals::NUM_c,
        0.0f64,
        0.0f64,
    );
    TRAN_Set_Value_double(
        CGlobals::HCL_nc,
        CGlobals::NUM_c * CGlobals::NUM_e[0 as ::core::ffi::c_int as usize],
        0.0f64,
        0.0f64,
    );
    TRAN_Set_Value_double(
        CGlobals::HCR_nc,
        CGlobals::NUM_c * CGlobals::NUM_e[1 as ::core::ffi::c_int as usize],
        0.0f64,
        0.0f64,
    );
    TRAN_Set_SurfOverlap_NC(
        comm1,
        b"left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        k2,
        k3,
    );
    TRAN_Set_SurfOverlap_NC(
        comm1,
        b"right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        k2,
        k3,
    );
    TRAN_Set_CentOverlap_NC(
        comm1,
        3 as ::core::ffi::c_int,
        SpinP_switch,
        k2,
        k3,
        order_GA,
        H1,
        H2,
        S1,
        nh,
        CntOLP,
        atomnum,
        Matomnum,
        M2G,
        G2ID,
        WhatSpecies,
        Spe_Total_CNO,
        FNAN,
        natn,
        ncn,
        atv_ijk,
    );
    GCR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    GCA = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    GRL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GRR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    SigmaL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    v1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    GCL_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GCR_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GCL_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GCR_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    'port_c_scope_10190: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_10353: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                if iw >= 0 as ::core::ffi::c_int {
                    'port_c_scope_10357: {
                        w.r = *r_energy.offset(iw as isize);
                        w.i = CGlobals::tran_dos_energyrange[2 as ::core::ffi::c_int as usize];
                        iside = 0 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            *CGlobals::H00_nc_e.offset(iside as isize),
                            *CGlobals::H01_nc_e.offset(iside as isize),
                            *CGlobals::S00_nc_e.offset(iside as isize),
                            *CGlobals::S01_nc_e.offset(iside as isize),
                            CGlobals::tran_surfgreen_iteration_max,
                            CGlobals::tran_surfgreen_eps,
                            GRL,
                        );
                        TRAN_Calc_SelfEnergy(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            GRL,
                            CGlobals::NUM_c,
                            CGlobals::HCL_nc,
                            CGlobals::SCL_nc,
                            SigmaL,
                        );
                        iside = 1 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            *CGlobals::H00_nc_e.offset(iside as isize),
                            *CGlobals::H01_nc_e.offset(iside as isize),
                            *CGlobals::S00_nc_e.offset(iside as isize),
                            *CGlobals::S01_nc_e.offset(iside as isize),
                            CGlobals::tran_surfgreen_iteration_max,
                            CGlobals::tran_surfgreen_eps,
                            GRR,
                        );
                        TRAN_Calc_SelfEnergy(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            GRR,
                            CGlobals::NUM_c,
                            CGlobals::HCR_nc,
                            CGlobals::SCR_nc,
                            SigmaR,
                        );
                        TRAN_Calc_CentGreen(
                            w,
                            CGlobals::NUM_c,
                            SigmaL,
                            SigmaR,
                            CGlobals::HCC_nc,
                            CGlobals::SCC_nc,
                            GCR,
                        );
                        iside = 0 as ::core::ffi::c_int;
                        TRAN_Calc_Hopping_G(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            CGlobals::NUM_c,
                            GRL,
                            GCR,
                            CGlobals::HCL_nc,
                            CGlobals::SCL_nc,
                            GCL_R,
                        );
                        iside = 1 as ::core::ffi::c_int;
                        TRAN_Calc_Hopping_G(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            CGlobals::NUM_c,
                            GRR,
                            GCR,
                            CGlobals::HCR_nc,
                            CGlobals::SCR_nc,
                            GCR_R,
                        );
                        w.r = *r_energy.offset(iw as isize);
                        w.i = -CGlobals::tran_dos_energyrange[2 as ::core::ffi::c_int as usize];
                        iside = 0 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            *CGlobals::H00_nc_e.offset(iside as isize),
                            *CGlobals::H01_nc_e.offset(iside as isize),
                            *CGlobals::S00_nc_e.offset(iside as isize),
                            *CGlobals::S01_nc_e.offset(iside as isize),
                            CGlobals::tran_surfgreen_iteration_max,
                            CGlobals::tran_surfgreen_eps,
                            GRL,
                        );
                        TRAN_Calc_SelfEnergy(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            GRL,
                            CGlobals::NUM_c,
                            CGlobals::HCL_nc,
                            CGlobals::SCL_nc,
                            SigmaL,
                        );
                        iside = 1 as ::core::ffi::c_int;
                        TRAN_Calc_SurfGreen_direct(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            *CGlobals::H00_nc_e.offset(iside as isize),
                            *CGlobals::H01_nc_e.offset(iside as isize),
                            *CGlobals::S00_nc_e.offset(iside as isize),
                            *CGlobals::S01_nc_e.offset(iside as isize),
                            CGlobals::tran_surfgreen_iteration_max,
                            CGlobals::tran_surfgreen_eps,
                            GRR,
                        );
                        TRAN_Calc_SelfEnergy(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            GRR,
                            CGlobals::NUM_c,
                            CGlobals::HCR_nc,
                            CGlobals::SCR_nc,
                            SigmaR,
                        );
                        TRAN_Calc_CentGreen(
                            w,
                            CGlobals::NUM_c,
                            SigmaL,
                            SigmaR,
                            CGlobals::HCC_nc,
                            CGlobals::SCC_nc,
                            GCA,
                        );
                        iside = 0 as ::core::ffi::c_int;
                        TRAN_Calc_Hopping_G(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            CGlobals::NUM_c,
                            GRL,
                            GCA,
                            CGlobals::HCL_nc,
                            CGlobals::SCL_nc,
                            GCL_A,
                        );
                        iside = 1 as ::core::ffi::c_int;
                        TRAN_Calc_Hopping_G(
                            w,
                            CGlobals::NUM_e[iside as usize],
                            CGlobals::NUM_c,
                            GRR,
                            GCA,
                            CGlobals::HCR_nc,
                            CGlobals::SCR_nc,
                            GCR_A,
                        );
                        q = 0 as ::core::ffi::c_int;
                        'port_c_scope_10385: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= atomnum {
                                'port_c_scope_11859: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_11864: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_11868: {
                                                GB_AN = *(*natn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                Rn = *(*ncn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                wanB = *WhatSpecies.offset(GB_AN as isize);
                                                tnoB = *Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                l1 = *(*atv_ijk.offset(Rn as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                l2 = *(*atv_ijk.offset(Rn as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                l3 = *(*atv_ijk.offset(Rn as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize);
                                                kRn = -(k2 * l2 as ::core::ffi::c_double
                                                    + k3 * l3 as ::core::ffi::c_double);
                                                si = sin(2.0f64 * PI * kRn);
                                                co = cos(2.0f64 * PI * kRn);
                                                'port_c_scope_11880: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_11884: {
                                                            sum1 = 0.0f64;
                                                            sum2 = 0.0f64;
                                                            'port_c_scope_11887: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_11947: {
                                                                        tmpr = -0.5f64
                                                                            * ((*GCR
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                                - (*GCA
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .i);
                                                                        tmpi = 0.5f64
                                                                            * ((*GCR
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                                - (*GCA
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .r);
                                                                        sum1 += (l1 == 0
                                                                            as ::core::ffi::c_int)
                                                                            as ::core::ffi::c_int
                                                                            as ::core::ffi::c_double
                                                                            * *S1.offset(q as isize)
                                                                            * (tmpr * co
                                                                                - tmpi * si);
                                                                        tmpr = -0.5f64
                                                                            * ((*GCR
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                        + CGlobals::NUM_c / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                        + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .i
                                                                                - (*GCA
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                            + CGlobals::NUM_c / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                            + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .i);
                                                                        tmpi = 0.5f64
                                                                            * ((*GCR
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                        + CGlobals::NUM_c / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                        + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                ))
                                                                                .r
                                                                                - (*GCA
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                            + CGlobals::NUM_c / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                            + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                    ))
                                                                                    .r);
                                                                        sum2 += (l1 == 0
                                                                            as ::core::ffi::c_int)
                                                                            as ::core::ffi::c_int
                                                                            as ::core::ffi::c_double
                                                                            * *S1.offset(q as isize)
                                                                            * (tmpr * co
                                                                                - tmpi * si);
                                                                        q += 1;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                            let fresh6 = &raw mut *(*(*Dos
                                                                .offset(iw as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                (Anum + i - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            *fresh6 = (*fresh6
                                                                as ::core::ffi::c_double
                                                                + k_op as ::core::ffi::c_float
                                                                    as ::core::ffi::c_double
                                                                    * sum1
                                                                    / PI)
                                                                as ::core::ffi::c_float;
                                                            let fresh7 = &raw mut *(*(*Dos
                                                                .offset(iw as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                (Anum + i - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            *fresh7 = (*fresh7
                                                                as ::core::ffi::c_double
                                                                + k_op as ::core::ffi::c_float
                                                                    as ::core::ffi::c_double
                                                                    * sum2
                                                                    / PI)
                                                                as ::core::ffi::c_float;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            LB_AN += 1;
                                        }
                                    }
                                }
                                AN += 1;
                            }
                        }
                        iside = 0 as ::core::ffi::c_int;
                        direction = -(1 as ::core::ffi::c_int);
                        'port_c_scope_10388: {
                            GA_AN = 1 as ::core::ffi::c_int;
                            while GA_AN <= atomnum {
                                'port_c_scope_11147: {
                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    if *CGlobals::TRAN_region.offset(GA_AN as isize)
                                        % 10 as ::core::ffi::c_int
                                        == 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_11153: {
                                            GA_AN_e =
                                                *CGlobals::TRAN_Original_Id.offset(GA_AN as isize);
                                            'port_c_scope_11155: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_11159: {
                                                        sum1 = 0.0f64;
                                                        sum2 = 0.0f64;
                                                        'port_c_scope_11162: {
                                                            LB_AN_e = 0 as ::core::ffi::c_int;
                                                            while LB_AN_e
                                                                <= *CGlobals::FNAN_e[iside as usize]
                                                                    .offset(GA_AN_e as isize)
                                                            {
                                                                'port_c_scope_11222: {
                                                                    GB_AN_e = *(*CGlobals::natn_e
                                                                        [iside as usize]
                                                                        .offset(GA_AN_e as isize))
                                                                    .offset(LB_AN_e as isize);
                                                                    Rn_e = *(*CGlobals::ncn_e
                                                                        [iside as usize]
                                                                        .offset(GA_AN_e as isize))
                                                                    .offset(LB_AN_e as isize);
                                                                    wanB = *CGlobals::WhatSpecies_e
                                                                        [iside as usize]
                                                                        .offset(GB_AN_e as isize);
                                                                    tnoB =
                                                                        *CGlobals::Spe_Total_CNO_e
                                                                            [iside as usize]
                                                                            .offset(wanB as isize);
                                                                    Bnum = *MP_e[iside as usize]
                                                                        .offset(GB_AN_e as isize);
                                                                    l1 = *(*CGlobals::atv_ijk_e
                                                                        [iside as usize]
                                                                        .offset(Rn_e as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                    l2 = *(*CGlobals::atv_ijk_e
                                                                        [iside as usize]
                                                                        .offset(Rn_e as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                    l3 = *(*CGlobals::atv_ijk_e
                                                                        [iside as usize]
                                                                        .offset(Rn_e as isize))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                    kRn = -(k2 * l2 as ::core::ffi::c_double
                                                                        + k3 * l3 as ::core::ffi::c_double);
                                                                    si = sin(2.0f64 * PI * kRn);
                                                                    co = cos(2.0f64 * PI * kRn);
                                                                    if l1 == direction {
                                                                        'port_c_scope_11236: {
                                                                            'port_c_scope_11237: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tnoB {
                                                                                    'port_c_scope_11241: {
                                                                                        tmpr = -0.5f64
                                                                                            * ((*GCL_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .i
                                                                                                - (*GCL_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i);
                                                                                        tmpi = 0.5f64
                                                                                            * ((*GCL_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .r
                                                                                                - (*GCL_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r);
                                                                                        sum1
                                                                                            += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(GA_AN_e as isize))
                                                                                                .offset(LB_AN_e as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) * (tmpr * co - tmpi * si);
                                                                                        tmpr = -0.5f64
                                                                                            * ((*GCL_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                        + CGlobals::NUM_e[0 as ::core::ffi::c_int as usize]
                                                                                                            / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                        + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .i
                                                                                                - (*GCL_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                            + CGlobals::NUM_e[0 as ::core::ffi::c_int as usize]
                                                                                                                / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                            + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i);
                                                                                        tmpi = 0.5f64
                                                                                            * ((*GCL_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                        + CGlobals::NUM_e[0 as ::core::ffi::c_int as usize]
                                                                                                            / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                        + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .r
                                                                                                - (*GCL_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                            + CGlobals::NUM_e[0 as ::core::ffi::c_int as usize]
                                                                                                                / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                            + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r);
                                                                                        sum2
                                                                                            += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(GA_AN_e as isize))
                                                                                                .offset(LB_AN_e as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) * (tmpr * co - tmpi * si);
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                LB_AN_e += 1;
                                                            }
                                                        }
                                                        let fresh8 = &raw mut *(*(*Dos
                                                            .offset(iw as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(
                                                            (Anum + i - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                        *fresh8 = (*fresh8 as ::core::ffi::c_double
                                                            + k_op as ::core::ffi::c_float
                                                                as ::core::ffi::c_double
                                                                * sum1
                                                                / PI)
                                                            as ::core::ffi::c_float;
                                                        let fresh9 = &raw mut *(*(*Dos
                                                            .offset(iw as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                        .offset(
                                                            (Anum + i - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                        *fresh9 = (*fresh9 as ::core::ffi::c_double
                                                            + k_op as ::core::ffi::c_float
                                                                as ::core::ffi::c_double
                                                                * sum2
                                                                / PI)
                                                            as ::core::ffi::c_float;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                GA_AN += 1;
                            }
                        }
                        iside = 1 as ::core::ffi::c_int;
                        direction = 1 as ::core::ffi::c_int;
                        'port_c_scope_10391: {
                            GA_AN = 1 as ::core::ffi::c_int;
                            while GA_AN <= atomnum {
                                'port_c_scope_10395: {
                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    if *CGlobals::TRAN_region.offset(GA_AN as isize)
                                        % 10 as ::core::ffi::c_int
                                        == 3 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_10401: {
                                            GA_AN_e =
                                                *CGlobals::TRAN_Original_Id.offset(GA_AN as isize);
                                            'port_c_scope_10403: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_10407: {
                                                        sum1 = 0.0f64;
                                                        sum2 = 0.0f64;
                                                        'port_c_scope_10410: {
                                                            LB_AN_e = 0 as ::core::ffi::c_int;
                                                            while LB_AN_e
                                                                <= *CGlobals::FNAN_e[iside as usize]
                                                                    .offset(GA_AN_e as isize)
                                                            {
                                                                'port_c_scope_10475: {
                                                                    GB_AN_e = *(*CGlobals::natn_e
                                                                        [iside as usize]
                                                                        .offset(GA_AN_e as isize))
                                                                    .offset(LB_AN_e as isize);
                                                                    Rn_e = *(*CGlobals::ncn_e
                                                                        [iside as usize]
                                                                        .offset(GA_AN_e as isize))
                                                                    .offset(LB_AN_e as isize);
                                                                    wanB = *CGlobals::WhatSpecies_e
                                                                        [iside as usize]
                                                                        .offset(GB_AN_e as isize);
                                                                    tnoB =
                                                                        *CGlobals::Spe_Total_CNO_e
                                                                            [iside as usize]
                                                                            .offset(wanB as isize);
                                                                    Bnum = *MP_e[iside as usize]
                                                                        .offset(GB_AN_e as isize);
                                                                    l1 = *(*CGlobals::atv_ijk_e
                                                                        [iside as usize]
                                                                        .offset(Rn_e as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                    l2 = *(*CGlobals::atv_ijk_e
                                                                        [iside as usize]
                                                                        .offset(Rn_e as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                    l3 = *(*CGlobals::atv_ijk_e
                                                                        [iside as usize]
                                                                        .offset(Rn_e as isize))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                    kRn = -(k2 * l2 as ::core::ffi::c_double
                                                                        + k3 * l3 as ::core::ffi::c_double);
                                                                    si = sin(2.0f64 * PI * kRn);
                                                                    co = cos(2.0f64 * PI * kRn);
                                                                    if l1 == direction {
                                                                        'port_c_scope_10489: {
                                                                            'port_c_scope_10490: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tnoB {
                                                                                    'port_c_scope_10494: {
                                                                                        tmpr = -0.5f64
                                                                                            * ((*GCR_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .i
                                                                                                - (*GCR_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i);
                                                                                        tmpi = 0.5f64
                                                                                            * ((*GCR_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .r
                                                                                                - (*GCR_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r);
                                                                                        sum1
                                                                                            += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(GA_AN_e as isize))
                                                                                                .offset(LB_AN_e as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) * (tmpr * co - tmpi * si);
                                                                                        tmpr = -0.5f64
                                                                                            * ((*GCR_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                        + CGlobals::NUM_e[1 as ::core::ffi::c_int as usize]
                                                                                                            / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                        + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .i
                                                                                                - (*GCR_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                            + CGlobals::NUM_e[1 as ::core::ffi::c_int as usize]
                                                                                                                / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                            + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i);
                                                                                        tmpi = 0.5f64
                                                                                            * ((*GCR_R
                                                                                                .offset(
                                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                        + CGlobals::NUM_e[1 as ::core::ffi::c_int as usize]
                                                                                                            / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                        + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                        - 1 as ::core::ffi::c_int) as isize,
                                                                                                ))
                                                                                                .r
                                                                                                - (*GCR_A
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int
                                                                                                            + CGlobals::NUM_e[1 as ::core::ffi::c_int as usize]
                                                                                                                / 2 as ::core::ffi::c_int) * CGlobals::NUM_c
                                                                                                            + (Anum + i + CGlobals::NUM_c / 2 as ::core::ffi::c_int)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r);
                                                                                        sum2
                                                                                            += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(GA_AN_e as isize))
                                                                                                .offset(LB_AN_e as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) * (tmpr * co - tmpi * si);
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                LB_AN_e += 1;
                                                            }
                                                        }
                                                        let fresh10 = &raw mut *(*(*Dos
                                                            .offset(iw as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(
                                                            (Anum + i - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                        *fresh10 = (*fresh10
                                                            as ::core::ffi::c_double
                                                            + k_op as ::core::ffi::c_float
                                                                as ::core::ffi::c_double
                                                                * sum1
                                                                / PI)
                                                            as ::core::ffi::c_float;
                                                        let fresh11 = &raw mut *(*(*Dos
                                                            .offset(iw as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                        .offset(
                                                            (Anum + i - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                        *fresh11 = (*fresh11
                                                            as ::core::ffi::c_double
                                                            + k_op as ::core::ffi::c_float
                                                                as ::core::ffi::c_double
                                                                * sum2
                                                                / PI)
                                                            as ::core::ffi::c_float;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                GA_AN += 1;
                            }
                        }
                    }
                }
            }
            Miw += 1;
        }
    }
    free(GCR_A as *mut ::core::ffi::c_void);
    free(GCL_A as *mut ::core::ffi::c_void);
    free(GCR_R as *mut ::core::ffi::c_void);
    free(GCL_R as *mut ::core::ffi::c_void);
    free(v1 as *mut ::core::ffi::c_void);
    free(SigmaR as *mut ::core::ffi::c_void);
    free(SigmaL as *mut ::core::ffi::c_void);
    free(GRR as *mut ::core::ffi::c_void);
    free(GRL as *mut ::core::ffi::c_void);
    free(GCR as *mut ::core::ffi::c_void);
    free(GCA as *mut ::core::ffi::c_void);
    free(MP_e[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(MP_e[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_10205: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_10225: {
                free(*iwIdx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(iwIdx as *mut ::core::ffi::c_void);
    free(r_energy as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_DFT_Dosout_NC(
    mut comm1: MPI_Comm,
    mut level_stdout: ::core::ffi::c_int,
    mut iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut Matomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut M2G: *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut SpeciesNum: ::core::ffi::c_int,
    mut filename: *mut ::core::ffi::c_char,
    mut filepath: *mut ::core::ffi::c_char,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut k_op: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut num_kloop0: ::core::ffi::c_int = 0;
    let mut parallel_mode: ::core::ffi::c_int = 0;
    let mut op_flag: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut T_op_flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_k_ID: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Dos: *mut *mut *mut ::core::ffi::c_float =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_float>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut H1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut S1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    MPI_Comm_size(comm1, &raw mut numprocs0);
    MPI_Comm_rank(comm1, &raw mut myid0);
    dtime(&raw mut TStime);
    if myid0 == Host_ID {
        'port_c_scope_14815: {
            printf(b"<TRAN_DFT_Dosout>\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    TRAN_Set_MP(
        0 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut CGlobals::NUM_c,
        &raw mut i,
    );
    Dos = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_float>() as size_t)
            .wrapping_mul(CGlobals::tran_dos_energydiv as size_t),
    ) as *mut *mut *mut ::core::ffi::c_float;
    'port_c_scope_8762: {
        ik = 0 as ::core::ffi::c_int;
        while ik < CGlobals::tran_dos_energydiv {
            'port_c_scope_14701: {
                let fresh0 = &raw mut *Dos.offset(ik as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_float>() as size_t).wrapping_mul(
                        (1 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_float;
                'port_c_scope_14703: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= 1 as ::core::ffi::c_int {
                        'port_c_scope_14707: {
                            let fresh1 = &raw mut *(*Dos.offset(ik as isize)).offset(spin as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
                                    .wrapping_mul(CGlobals::NUM_c as size_t),
                            ) as *mut ::core::ffi::c_float;
                            'port_c_scope_14709: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::NUM_c {
                                    *(*(*Dos.offset(ik as isize)).offset(spin as isize))
                                        .offset(i as isize) = 0.0f32;
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    op_flag = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::TRAN_dos_Kspace_grid2 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_8764: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_14637: {
                let fresh2 = &raw mut *op_flag.offset(i2 as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::TRAN_dos_Kspace_grid3 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_14639: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < CGlobals::TRAN_dos_Kspace_grid3 {
                        'port_c_scope_14643: {
                            *(*op_flag.offset(i2 as isize)).offset(i3 as isize) =
                                1 as ::core::ffi::c_int;
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_8766: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_14593: {
                'port_c_scope_14594: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < CGlobals::TRAN_dos_Kspace_grid3 {
                        'port_c_scope_14598: {
                            if (0 as ::core::ffi::c_int)
                                < *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                            {
                                T_knum += 1;
                            }
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    T_KGrids2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_double;
    T_KGrids3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_double;
    T_op_flag = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_int;
    T_k_ID = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_int;
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_8772: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_14421: {
                k2 = -0.5f64
                    + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                        / (2.0f64 * CGlobals::TRAN_dos_Kspace_grid2 as ::core::ffi::c_double)
                    + Shift_K_Point;
                'port_c_scope_14423: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < CGlobals::TRAN_dos_Kspace_grid3 {
                        'port_c_scope_14427: {
                            k3 = -0.5f64
                                + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64
                                        * CGlobals::TRAN_dos_Kspace_grid3 as ::core::ffi::c_double)
                                - Shift_K_Point;
                            if (0 as ::core::ffi::c_int)
                                < *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                            {
                                'port_c_scope_14431: {
                                    *T_KGrids2.offset(T_knum as isize) = k2;
                                    *T_KGrids3.offset(T_knum as isize) = k3;
                                    *T_op_flag.offset(T_knum as isize) =
                                        *(*op_flag.offset(i2 as isize)).offset(i3 as isize);
                                    T_knum += 1;
                                }
                            }
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    if numprocs0 < T_knum {
        'port_c_scope_14057: {
            parallel_mode = 0 as ::core::ffi::c_int;
            'port_c_scope_14227: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_14310: {
                        tmp = T_knum as ::core::ffi::c_double / numprocs0 as ::core::ffi::c_double;
                        S_knum = (ID as ::core::ffi::c_double * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int;
                        E_knum = ((ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        if ID == numprocs0 - 1 as ::core::ffi::c_int {
                            E_knum = T_knum - 1 as ::core::ffi::c_int;
                        }
                        if E_knum < 0 as ::core::ffi::c_int {
                            E_knum = 0 as ::core::ffi::c_int;
                        }
                        'port_c_scope_14316: {
                            k = S_knum;
                            while k <= E_knum {
                                'port_c_scope_14320: {
                                    *T_k_ID.offset(k as isize) = ID;
                                }
                                k += 1;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tmp = T_knum as ::core::ffi::c_double / numprocs0 as ::core::ffi::c_double;
            S_knum = (myid0 as ::core::ffi::c_double * (tmp + 1.0e-12f64)) as ::core::ffi::c_int;
            E_knum = ((myid0 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                * (tmp + 1.0e-12f64)) as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int;
            if myid0 == numprocs0 - 1 as ::core::ffi::c_int {
                E_knum = T_knum - 1 as ::core::ffi::c_int;
            }
            if E_knum < 0 as ::core::ffi::c_int {
                E_knum = 0 as ::core::ffi::c_int;
            }
            num_kloop0 = E_knum - S_knum + 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_14058: {
            parallel_mode = 1 as ::core::ffi::c_int;
            num_kloop0 = 1 as ::core::ffi::c_int;
            Num_Comm_World1 = T_knum;
            NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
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
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                comm1,
                myid0,
                numprocs0,
                Num_Comm_World1,
                &raw mut myworld1,
                MPI_CommWD1,
                NPROCS_ID1,
                Comm_World1,
                NPROCS_WD1,
                Comm_World_StartID1,
            );
            MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
            MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
            S_knum = myworld1;
            'port_c_scope_14071: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_14075: {
                        *T_k_ID.offset(k as isize) = *Comm_World_StartID1.offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    order_GA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    size_H1 = Get_OneD_HS_Col(
        0 as ::core::ffi::c_int,
        *nh.offset(0 as ::core::ffi::c_int as isize),
        &raw mut tmp,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    H1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_8781: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_13930: {
                let fresh3 = &raw mut *H1.offset(spin as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(size_H1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    H2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_8783: {
        k = 0 as ::core::ffi::c_int;
        while k < 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            'port_c_scope_13887: {
                let fresh4 = &raw mut *H2.offset(k as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(size_H1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    S1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_8785: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_13832: {
                size_H1 = Get_OneD_HS_Col(
                    1 as ::core::ffi::c_int,
                    *nh.offset(spin as isize),
                    *H1.offset(spin as isize),
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
            }
            spin += 1;
        }
    }
    'port_c_scope_8786: {
        k = 0 as ::core::ffi::c_int;
        while k < 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            'port_c_scope_13788: {
                size_H1 = Get_OneD_HS_Col(
                    1 as ::core::ffi::c_int,
                    *ImNL.offset(k as isize),
                    *H2.offset(k as isize),
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
            }
            k += 1;
        }
    }
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        CntOLP,
        S1,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    'port_c_scope_8788: {
        kloop0 = 0 as ::core::ffi::c_int;
        while kloop0 < num_kloop0 {
            'port_c_scope_10019: {
                kloop = S_knum + kloop0;
                k2 = *T_KGrids2.offset(kloop as isize);
                k3 = *T_KGrids3.offset(kloop as isize);
                k_op = *T_op_flag.offset(kloop as isize);
                if parallel_mode != 0 {
                    'port_c_scope_10026: {
                        TRAN_DFT_Kdependent_NC(
                            *MPI_CommWD1.offset(myworld1 as isize),
                            parallel_mode,
                            numprocs1,
                            myid1,
                            level_stdout,
                            iter,
                            SpinP_switch,
                            k2,
                            k3,
                            k_op,
                            order_GA,
                            H1,
                            H2,
                            S1,
                            nh,
                            ImNL,
                            CntOLP,
                            atomnum,
                            Matomnum,
                            WhatSpecies,
                            Spe_Total_CNO,
                            FNAN,
                            natn,
                            ncn,
                            M2G,
                            G2ID,
                            atv_ijk,
                            List_YOUSO,
                            Dos,
                            EDM,
                            Eele0,
                            Eele1,
                        );
                    }
                } else {
                    'port_c_scope_10027: {
                        TRAN_DFT_Kdependent_NC(
                            comm1,
                            parallel_mode,
                            1 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                            level_stdout,
                            iter,
                            SpinP_switch,
                            k2,
                            k3,
                            k_op,
                            order_GA,
                            H1,
                            H2,
                            S1,
                            nh,
                            ImNL,
                            CntOLP,
                            atomnum,
                            Matomnum,
                            WhatSpecies,
                            Spe_Total_CNO,
                            FNAN,
                            natn,
                            ncn,
                            M2G,
                            G2ID,
                            atv_ijk,
                            List_YOUSO,
                            Dos,
                            EDM,
                            Eele0,
                            Eele1,
                        );
                    }
                }
            }
            kloop0 += 1;
        }
    }
    MPI_Barrier(comm1);
    TRAN_Set_MP(
        0 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut CGlobals::NUM_c,
        &raw mut i,
    );
    'port_c_scope_8791: {
        let mut Dos0: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
        Dos0 = malloc(
            (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
                .wrapping_mul(CGlobals::NUM_c as size_t),
        ) as *mut ::core::ffi::c_float;
        tmp = 1.0f64
            / (CGlobals::TRAN_dos_Kspace_grid2 * CGlobals::TRAN_dos_Kspace_grid3)
                as ::core::ffi::c_double;
        'port_c_scope_9836: {
            ik = 0 as ::core::ffi::c_int;
            while ik < CGlobals::tran_dos_energydiv {
                'port_c_scope_9848: {
                    'port_c_scope_9849: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= 1 as ::core::ffi::c_int {
                            'port_c_scope_9853: {
                                MPI_Reduce(
                                    (*(*Dos.offset(ik as isize)).offset(spin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_float
                                        as *const ::core::ffi::c_void,
                                    Dos0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_float
                                        as *mut ::core::ffi::c_void,
                                    CGlobals::NUM_c,
                                    &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                        as MPI_Op,
                                    Host_ID,
                                    comm1,
                                );
                                MPI_Barrier(comm1);
                                'port_c_scope_9856: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::NUM_c {
                                        *(*(*Dos.offset(ik as isize)).offset(spin as isize))
                                            .offset(i as isize) = (*Dos0.offset(i as isize)
                                            as ::core::ffi::c_double
                                            * tmp)
                                            as ::core::ffi::c_float;
                                        i += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
                ik += 1;
            }
        }
        free(Dos0 as *mut ::core::ffi::c_void);
    }
    if myid0 == Host_ID {
        'port_c_scope_9125: {
            let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
            let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
            let mut l: ::core::ffi::c_int = 0;
            let mut MaxL: ::core::ffi::c_int = 0;
            let mut r_energy: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut de: ::core::ffi::c_double = 0.;
            let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
            r_energy = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::tran_dos_energydiv as size_t),
            ) as *mut ::core::ffi::c_double;
            de = (CGlobals::tran_dos_energyrange[1 as ::core::ffi::c_int as usize]
                - CGlobals::tran_dos_energyrange[0 as ::core::ffi::c_int as usize])
                / CGlobals::tran_dos_energydiv as ::core::ffi::c_double;
            'port_c_scope_9133: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::tran_dos_energydiv {
                    'port_c_scope_9765: {
                        *r_energy.offset(i as isize) = CGlobals::tran_dos_energyrange
                            [0 as ::core::ffi::c_int as usize]
                            + de * i as ::core::ffi::c_double
                            + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize];
                    }
                    i += 1;
                }
            }
            sprintf(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"%s%s.Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_9343: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_9344: {
                    printf(b"  write eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_eig,
                        b"mode        6\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"NonCol      0\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"N           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::NUM_c,
                    );
                    fprintf(
                        fp_eig,
                        b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp_eig,
                        b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::tran_dos_energyrange[0 as ::core::ffi::c_int as usize],
                        CGlobals::tran_dos_energyrange[1 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp_eig,
                        b"Kgrid       %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp_eig,
                        b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        atomnum,
                    );
                    fprintf(
                        fp_eig,
                        b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_9354: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= atomnum {
                            'port_c_scope_9621: {
                                fprintf(
                                    fp_eig,
                                    b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                    *WhatSpecies.offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"\nWhatSpecies>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"SpeciesNum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        SpeciesNum,
                    );
                    fprintf(
                        fp_eig,
                        b"<Spe_Total_CNO\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_9358: {
                        i = 0 as ::core::ffi::c_int;
                        while i < SpeciesNum {
                            'port_c_scope_9570: {
                                fprintf(
                                    fp_eig,
                                    b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                    *Spe_Total_CNO.offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"\nSpe_Total_CNO>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    MaxL = 4 as ::core::ffi::c_int;
                    fprintf(
                        fp_eig,
                        b"MaxL           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        4 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp_eig,
                        b"<Spe_Num_CBasis\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_9363: {
                        i = 0 as ::core::ffi::c_int;
                        while i < SpeciesNum {
                            'port_c_scope_9490: {
                                'port_c_scope_9491: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= MaxL {
                                        'port_c_scope_9503: {
                                            fprintf(
                                                fp_eig,
                                                b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                                *(*Spe_Num_CBasis.offset(i as isize))
                                                    .offset(l as isize),
                                            );
                                        }
                                        l += 1;
                                    }
                                }
                                fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"Spe_Num_CBasis>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"ChemP       %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp_eig,
                        b"irange      %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_int,
                        CGlobals::tran_dos_energydiv - 1 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp_eig,
                        b"<Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_9368: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= 1 as ::core::ffi::c_int {
                            'port_c_scope_9389: {
                                fprintf(
                                    fp_eig,
                                    b"%d %d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                );
                                'port_c_scope_9391: {
                                    ik = 0 as ::core::ffi::c_int;
                                    while ik < CGlobals::tran_dos_energydiv {
                                        'port_c_scope_9403: {
                                            fprintf(
                                                fp_eig,
                                                b"%lf \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *r_energy.offset(ik as isize),
                                            );
                                        }
                                        ik += 1;
                                    }
                                }
                                fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                            spin += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"Eigenvalues>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fclose(fp_eig);
                }
            }
            printf(b"  write eigenvectors\n\0" as *const u8 as *const ::core::ffi::c_char);
            sprintf(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"%s%s.Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
            );
            fp_ev = fopen(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_ev.is_null() {
                'port_c_scope_9148: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_ev as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_9149: {
                    'port_c_scope_9150: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= 1 as ::core::ffi::c_int {
                            'port_c_scope_9162: {
                                'port_c_scope_9163: {
                                    ik = 0 as ::core::ffi::c_int;
                                    while ik < CGlobals::tran_dos_energydiv {
                                        'port_c_scope_9167: {
                                            i_vec[2 as ::core::ffi::c_int as usize] =
                                                0 as ::core::ffi::c_int;
                                            i_vec[1 as ::core::ffi::c_int as usize] =
                                                i_vec[2 as ::core::ffi::c_int as usize];
                                            i_vec[0 as ::core::ffi::c_int as usize] =
                                                i_vec[1 as ::core::ffi::c_int as usize];
                                            if myid0 == Host_ID {
                                                fwrite(
                                                    &raw mut i_vec as *mut ::core::ffi::c_int
                                                        as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    3 as size_t,
                                                    fp_ev,
                                                );
                                            }
                                            'port_c_scope_9170: {
                                                GA_AN = 1 as ::core::ffi::c_int;
                                                while GA_AN <= atomnum {
                                                    'port_c_scope_9174: {
                                                        wanA = *WhatSpecies.offset(GA_AN as isize);
                                                        tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                        Anum = *MP.offset(GA_AN as isize);
                                                        fwrite(
                                                            (*(*Dos.offset(ik as isize))
                                                                .offset(spin as isize))
                                                            .offset(
                                                                (Anum - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                                as *mut ::core::ffi::c_float
                                                                as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_float,
                                                            >(
                                                            )
                                                                as size_t,
                                                            tnoA as size_t,
                                                            fp_ev,
                                                        );
                                                    }
                                                    GA_AN += 1;
                                                }
                                            }
                                        }
                                        ik += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    fclose(fp_ev);
                }
            }
            free(r_energy as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_8793: {
        ik = 0 as ::core::ffi::c_int;
        while ik < CGlobals::tran_dos_energydiv {
            'port_c_scope_9075: {
                'port_c_scope_9076: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= 1 as ::core::ffi::c_int {
                        'port_c_scope_9092: {
                            free(*(*Dos.offset(ik as isize)).offset(spin as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(*Dos.offset(ik as isize) as *mut ::core::ffi::c_void);
            }
            ik += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
    'port_c_scope_8795: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_9041: {
                free(*op_flag.offset(i2 as isize) as *mut ::core::ffi::c_void);
            }
            i2 += 1;
        }
    }
    free(op_flag as *mut ::core::ffi::c_void);
    free(T_KGrids2 as *mut ::core::ffi::c_void);
    free(T_KGrids3 as *mut ::core::ffi::c_void);
    free(T_op_flag as *mut ::core::ffi::c_void);
    free(T_k_ID as *mut ::core::ffi::c_void);
    if T_knum <= numprocs0 {
        'port_c_scope_8936: {
            if Num_Comm_World1 <= numprocs0 {
                'port_c_scope_8979: {
                    MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
                }
            }
            free(NPROCS_ID1 as *mut ::core::ffi::c_void);
            free(Comm_World1 as *mut ::core::ffi::c_void);
            free(NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(MPI_CommWD1 as *mut ::core::ffi::c_void);
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    free(order_GA as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    'port_c_scope_8807: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_8877: {
                free(*H1.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(H1 as *mut ::core::ffi::c_void);
    'port_c_scope_8809: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
            'port_c_scope_8844: {
                free(*H2.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(H2 as *mut ::core::ffi::c_void);
    free(S1 as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
unsafe extern "C" fn TRAN_DFT_Kdependent_Col(
    mut comm1: MPI_Comm,
    mut parallel_mode: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut myid: ::core::ffi::c_int,
    mut level_stdout: ::core::ffi::c_int,
    mut iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut k_op: ::core::ffi::c_int,
    mut order_GA: *mut ::core::ffi::c_int,
    mut H1: *mut *mut ::core::ffi::c_double,
    mut S1: *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut Matomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut M2G: *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut Dos: *mut *mut *mut ::core::ffi::c_float,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP_e: [*mut ::core::ffi::c_int; 2] = [::core::ptr::null_mut::<::core::ffi::c_int>(); 2];
    let mut iw: ::core::ffi::c_int = 0;
    let mut iw_method: ::core::ffi::c_int = 0;
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut w_weight: dcomplex = dcomplex { r: 0., i: 0. };
    let mut GCR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCA: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GRR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut SigmaR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCL_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCR_R: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCL_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GCR_A: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut v1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmpr: ::core::ffi::c_double = 0.;
    let mut tmpi: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut direction: ::core::ffi::c_int = 0;
    let mut LB_AN_e: ::core::ffi::c_int = 0;
    let mut GB_AN_e: ::core::ffi::c_int = 0;
    let mut GA_AN_e: ::core::ffi::c_int = 0;
    let mut Rn_e: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut iwIdx: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Miwmax: ::core::ffi::c_int = 0;
    let mut Miw: ::core::ffi::c_int = 0;
    let mut iw0: ::core::ffi::c_int = 0;
    let mut r_energy: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut de: ::core::ffi::c_double = 0.;
    Miwmax = CGlobals::tran_dos_energydiv / numprocs + 1 as ::core::ffi::c_int;
    iwIdx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_16270: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_19345: {
                let fresh16 = &raw mut *iwIdx.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(Miwmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    TRAN_Distribute_Node_Idx(
        0 as ::core::ffi::c_int,
        CGlobals::tran_dos_energydiv - 1 as ::core::ffi::c_int,
        numprocs,
        Miwmax,
        iwIdx,
    );
    r_energy = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::tran_dos_energydiv as size_t),
    ) as *mut ::core::ffi::c_double;
    de = (CGlobals::tran_dos_energyrange[1 as ::core::ffi::c_int as usize]
        - CGlobals::tran_dos_energyrange[0 as ::core::ffi::c_int as usize])
        / CGlobals::tran_dos_energydiv as ::core::ffi::c_double;
    'port_c_scope_16274: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::tran_dos_energydiv {
            'port_c_scope_19264: {
                *r_energy.offset(i as isize) = CGlobals::tran_dos_energyrange
                    [0 as ::core::ffi::c_int as usize]
                    + de * i as ::core::ffi::c_double
                    + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize];
            }
            i += 1;
        }
    }
    TRAN_Set_MP(
        0 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut CGlobals::NUM_c,
        &raw mut i,
    );
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::NUM_c + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    TRAN_Set_MP(
        1 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut CGlobals::NUM_c,
        MP,
    );
    MP_e[0 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    TRAN_Set_MP(
        1 as ::core::ffi::c_int,
        CGlobals::atomnum_e[0 as ::core::ffi::c_int as usize],
        CGlobals::WhatSpecies_e[0 as ::core::ffi::c_int as usize],
        CGlobals::Spe_Total_CNO_e[0 as ::core::ffi::c_int as usize],
        &raw mut i,
        MP_e[0 as ::core::ffi::c_int as usize],
    );
    MP_e[1 as ::core::ffi::c_int as usize] = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    TRAN_Set_MP(
        1 as ::core::ffi::c_int,
        CGlobals::atomnum_e[1 as ::core::ffi::c_int as usize],
        CGlobals::WhatSpecies_e[1 as ::core::ffi::c_int as usize],
        CGlobals::Spe_Total_CNO_e[1 as ::core::ffi::c_int as usize],
        &raw mut i,
        MP_e[1 as ::core::ffi::c_int as usize],
    );
    TRAN_Set_Value_double(
        CGlobals::SCC,
        CGlobals::NUM_c * CGlobals::NUM_c,
        0.0f64,
        0.0f64,
    );
    TRAN_Set_Value_double(
        CGlobals::SCL,
        CGlobals::NUM_c * CGlobals::NUM_e[0 as ::core::ffi::c_int as usize],
        0.0f64,
        0.0f64,
    );
    TRAN_Set_Value_double(
        CGlobals::SCR,
        CGlobals::NUM_c * CGlobals::NUM_e[1 as ::core::ffi::c_int as usize],
        0.0f64,
        0.0f64,
    );
    'port_c_scope_16285: {
        k = 0 as ::core::ffi::c_int;
        while k <= SpinP_switch {
            'port_c_scope_19019: {
                TRAN_Set_Value_double(
                    *CGlobals::HCC.offset(k as isize),
                    CGlobals::NUM_c * CGlobals::NUM_c,
                    0.0f64,
                    0.0f64,
                );
                TRAN_Set_Value_double(
                    *CGlobals::HCL.offset(k as isize),
                    CGlobals::NUM_c * CGlobals::NUM_e[0 as ::core::ffi::c_int as usize],
                    0.0f64,
                    0.0f64,
                );
                TRAN_Set_Value_double(
                    *CGlobals::HCR.offset(k as isize),
                    CGlobals::NUM_c * CGlobals::NUM_e[1 as ::core::ffi::c_int as usize],
                    0.0f64,
                    0.0f64,
                );
            }
            k += 1;
        }
    }
    TRAN_Set_SurfOverlap(
        comm1,
        b"left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        k2,
        k3,
    );
    TRAN_Set_SurfOverlap(
        comm1,
        b"right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        k2,
        k3,
    );
    TRAN_Set_CentOverlap(
        comm1,
        3 as ::core::ffi::c_int,
        SpinP_switch,
        k2,
        k3,
        order_GA,
        H1,
        S1,
        nh,
        CntOLP,
        atomnum,
        Matomnum,
        M2G,
        G2ID,
        WhatSpecies,
        Spe_Total_CNO,
        FNAN,
        natn,
        ncn,
        atv_ijk,
    );
    GCR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    GCA = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    GRL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GRR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    SigmaL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    SigmaR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    v1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    GCL_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GCR_R = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GCL_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    GCR_A = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    'port_c_scope_16300: {
        Miw = 0 as ::core::ffi::c_int;
        while Miw < Miwmax {
            'port_c_scope_16462: {
                iw = *(*iwIdx.offset(myid as isize)).offset(Miw as isize);
                'port_c_scope_16464: {
                    k = 0 as ::core::ffi::c_int;
                    while k <= SpinP_switch {
                        'port_c_scope_16468: {
                            if iw >= 0 as ::core::ffi::c_int {
                                'port_c_scope_16471: {
                                    w.r = *r_energy.offset(iw as isize);
                                    w.i = CGlobals::tran_dos_energyrange
                                        [2 as ::core::ffi::c_int as usize];
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        CGlobals::NUM_e[iside as usize],
                                        *(*CGlobals::H00_e.offset(iside as isize))
                                            .offset(k as isize),
                                        *(*CGlobals::H01_e.offset(iside as isize))
                                            .offset(k as isize),
                                        *CGlobals::S00_e.offset(iside as isize),
                                        *CGlobals::S01_e.offset(iside as isize),
                                        CGlobals::tran_surfgreen_iteration_max,
                                        CGlobals::tran_surfgreen_eps,
                                        GRL,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        CGlobals::NUM_e[iside as usize],
                                        GRL,
                                        CGlobals::NUM_c,
                                        *CGlobals::HCL.offset(k as isize),
                                        CGlobals::SCL,
                                        SigmaL,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_SurfGreen_direct(
                                        w,
                                        CGlobals::NUM_e[iside as usize],
                                        *(*CGlobals::H00_e.offset(iside as isize))
                                            .offset(k as isize),
                                        *(*CGlobals::H01_e.offset(iside as isize))
                                            .offset(k as isize),
                                        *CGlobals::S00_e.offset(iside as isize),
                                        *CGlobals::S01_e.offset(iside as isize),
                                        CGlobals::tran_surfgreen_iteration_max,
                                        CGlobals::tran_surfgreen_eps,
                                        GRR,
                                    );
                                    TRAN_Calc_SelfEnergy(
                                        w,
                                        CGlobals::NUM_e[iside as usize],
                                        GRR,
                                        CGlobals::NUM_c,
                                        *CGlobals::HCR.offset(k as isize),
                                        CGlobals::SCR,
                                        SigmaR,
                                    );
                                    TRAN_Calc_CentGreen(
                                        w,
                                        CGlobals::NUM_c,
                                        SigmaL,
                                        SigmaR,
                                        *CGlobals::HCC.offset(k as isize),
                                        CGlobals::SCC,
                                        GCR,
                                    );
                                    iside = 0 as ::core::ffi::c_int;
                                    TRAN_Calc_Hopping_G(
                                        w,
                                        CGlobals::NUM_e[iside as usize],
                                        CGlobals::NUM_c,
                                        GRL,
                                        GCR,
                                        *CGlobals::HCL.offset(k as isize),
                                        CGlobals::SCL,
                                        GCL_R,
                                    );
                                    iside = 1 as ::core::ffi::c_int;
                                    TRAN_Calc_Hopping_G(
                                        w,
                                        CGlobals::NUM_e[iside as usize],
                                        CGlobals::NUM_c,
                                        GRR,
                                        GCR,
                                        *CGlobals::HCR.offset(k as isize),
                                        CGlobals::SCR,
                                        GCR_R,
                                    );
                                    if CGlobals::TRAN_dos_Kspace_grid2 != 1 as ::core::ffi::c_int
                                        || CGlobals::TRAN_dos_Kspace_grid3
                                            != 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_18160: {
                                            w.r = *r_energy.offset(iw as isize);
                                            w.i = -CGlobals::tran_dos_energyrange
                                                [2 as ::core::ffi::c_int as usize];
                                            iside = 0 as ::core::ffi::c_int;
                                            TRAN_Calc_SurfGreen_direct(
                                                w,
                                                CGlobals::NUM_e[iside as usize],
                                                *(*CGlobals::H00_e.offset(iside as isize))
                                                    .offset(k as isize),
                                                *(*CGlobals::H01_e.offset(iside as isize))
                                                    .offset(k as isize),
                                                *CGlobals::S00_e.offset(iside as isize),
                                                *CGlobals::S01_e.offset(iside as isize),
                                                CGlobals::tran_surfgreen_iteration_max,
                                                CGlobals::tran_surfgreen_eps,
                                                GRL,
                                            );
                                            TRAN_Calc_SelfEnergy(
                                                w,
                                                CGlobals::NUM_e[iside as usize],
                                                GRL,
                                                CGlobals::NUM_c,
                                                *CGlobals::HCL.offset(k as isize),
                                                CGlobals::SCL,
                                                SigmaL,
                                            );
                                            iside = 1 as ::core::ffi::c_int;
                                            TRAN_Calc_SurfGreen_direct(
                                                w,
                                                CGlobals::NUM_e[iside as usize],
                                                *(*CGlobals::H00_e.offset(iside as isize))
                                                    .offset(k as isize),
                                                *(*CGlobals::H01_e.offset(iside as isize))
                                                    .offset(k as isize),
                                                *CGlobals::S00_e.offset(iside as isize),
                                                *CGlobals::S01_e.offset(iside as isize),
                                                CGlobals::tran_surfgreen_iteration_max,
                                                CGlobals::tran_surfgreen_eps,
                                                GRR,
                                            );
                                            TRAN_Calc_SelfEnergy(
                                                w,
                                                CGlobals::NUM_e[iside as usize],
                                                GRR,
                                                CGlobals::NUM_c,
                                                *CGlobals::HCR.offset(k as isize),
                                                CGlobals::SCR,
                                                SigmaR,
                                            );
                                            TRAN_Calc_CentGreen(
                                                w,
                                                CGlobals::NUM_c,
                                                SigmaL,
                                                SigmaR,
                                                *CGlobals::HCC.offset(k as isize),
                                                CGlobals::SCC,
                                                GCA,
                                            );
                                            iside = 0 as ::core::ffi::c_int;
                                            TRAN_Calc_Hopping_G(
                                                w,
                                                CGlobals::NUM_e[iside as usize],
                                                CGlobals::NUM_c,
                                                GRL,
                                                GCA,
                                                *CGlobals::HCL.offset(k as isize),
                                                CGlobals::SCL,
                                                GCL_A,
                                            );
                                            iside = 1 as ::core::ffi::c_int;
                                            TRAN_Calc_Hopping_G(
                                                w,
                                                CGlobals::NUM_e[iside as usize],
                                                CGlobals::NUM_c,
                                                GRR,
                                                GCA,
                                                *CGlobals::HCR.offset(k as isize),
                                                CGlobals::SCR,
                                                GCR_A,
                                            );
                                        }
                                    }
                                    q = 0 as ::core::ffi::c_int;
                                    'port_c_scope_16487: {
                                        AN = 1 as ::core::ffi::c_int;
                                        while AN <= atomnum {
                                            'port_c_scope_17624: {
                                                GA_AN = *order_GA.offset(AN as isize);
                                                wanA = *WhatSpecies.offset(GA_AN as isize);
                                                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                Anum = *MP.offset(GA_AN as isize);
                                                'port_c_scope_17629: {
                                                    LB_AN = 0 as ::core::ffi::c_int;
                                                    while LB_AN <= *FNAN.offset(GA_AN as isize) {
                                                        'port_c_scope_17633: {
                                                            GB_AN = *(*natn.offset(GA_AN as isize))
                                                                .offset(LB_AN as isize);
                                                            Rn = *(*ncn.offset(GA_AN as isize))
                                                                .offset(LB_AN as isize);
                                                            wanB =
                                                                *WhatSpecies.offset(GB_AN as isize);
                                                            tnoB = *Spe_Total_CNO
                                                                .offset(wanB as isize);
                                                            Bnum = *MP.offset(GB_AN as isize);
                                                            l1 = *(*atv_ijk.offset(Rn as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            l2 = *(*atv_ijk.offset(Rn as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            l3 = *(*atv_ijk.offset(Rn as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            kRn = -(k2
                                                                * l2 as ::core::ffi::c_double
                                                                + k3 * l3 as ::core::ffi::c_double);
                                                            si = sin(2.0f64 * PI * kRn);
                                                            co = cos(2.0f64 * PI * kRn);
                                                            if CGlobals::TRAN_dos_Kspace_grid2
                                                                == 1 as ::core::ffi::c_int
                                                                && CGlobals::TRAN_dos_Kspace_grid3
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_17647: {
                                                                    'port_c_scope_17864: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tnoA {
                                                                            'port_c_scope_17868: {
                                                                                sum = 0.0f64;
                                                                                'port_c_scope_17870: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tnoB {
                                                                                        'port_c_scope_17903: {
                                                                                            sum
                                                                                                += (l1 == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                                                                    as ::core::ffi::c_double * *S1.offset(q as isize)
                                                                                                    * -(*GCR
                                                                                                        .offset(
                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                        ))
                                                                                                        .i;
                                                                                            q += 1;
                                                                                        }
                                                                                        j += 1;
                                                                                    }
                                                                                }
                                                                                let fresh17 = &raw mut *(*(*Dos.offset(iw as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset((Anum + i - 1 as ::core::ffi::c_int) as isize);
                                                                                *fresh17 = (*fresh17 as ::core::ffi::c_double
                                                                                    + k_op as ::core::ffi::c_float as ::core::ffi::c_double
                                                                                        * sum / PI) as ::core::ffi::c_float;
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                }
                                                            } else {
                                                                'port_c_scope_17648: {
                                                                    'port_c_scope_17649: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tnoA {
                                                                            'port_c_scope_17653: {
                                                                                sum = 0.0f64;
                                                                                'port_c_scope_17655: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tnoB {
                                                                                        'port_c_scope_17688: {
                                                                                            tmpr = -0.5f64
                                                                                                * ((*GCR
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .i
                                                                                                    - (*GCA
                                                                                                        .offset(
                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                        ))
                                                                                                        .i);
                                                                                            tmpi = 0.5f64
                                                                                                * ((*GCR
                                                                                                    .offset(
                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                    ))
                                                                                                    .r
                                                                                                    - (*GCA
                                                                                                        .offset(
                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                        ))
                                                                                                        .r);
                                                                                            sum
                                                                                                += (l1 == 0 as ::core::ffi::c_int) as ::core::ffi::c_int
                                                                                                    as ::core::ffi::c_double * *S1.offset(q as isize)
                                                                                                    * (tmpr * co - tmpi * si);
                                                                                            q += 1;
                                                                                        }
                                                                                        j += 1;
                                                                                    }
                                                                                }
                                                                                let fresh18 = &raw mut *(*(*Dos.offset(iw as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset((Anum + i - 1 as ::core::ffi::c_int) as isize);
                                                                                *fresh18 = (*fresh18 as ::core::ffi::c_double
                                                                                    + k_op as ::core::ffi::c_float as ::core::ffi::c_double
                                                                                        * sum / PI) as ::core::ffi::c_float;
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        LB_AN += 1;
                                                    }
                                                }
                                            }
                                            AN += 1;
                                        }
                                    }
                                    iside = 0 as ::core::ffi::c_int;
                                    direction = -(1 as ::core::ffi::c_int);
                                    'port_c_scope_16490: {
                                        GA_AN = 1 as ::core::ffi::c_int;
                                        while GA_AN <= atomnum {
                                            'port_c_scope_17073: {
                                                wanA = *WhatSpecies.offset(GA_AN as isize);
                                                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                Anum = *MP.offset(GA_AN as isize);
                                                if *CGlobals::TRAN_region.offset(GA_AN as isize)
                                                    % 10 as ::core::ffi::c_int
                                                    == 2 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_17079: {
                                                        GA_AN_e = *CGlobals::TRAN_Original_Id
                                                            .offset(GA_AN as isize);
                                                        'port_c_scope_17081: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_17085: {
                                                                    sum = 0.0f64;
                                                                    'port_c_scope_17087: {
                                                                        LB_AN_e =
                                                                            0 as ::core::ffi::c_int;
                                                                        while LB_AN_e
                                                                            <= *CGlobals::FNAN_e
                                                                                [iside as usize]
                                                                                .offset(
                                                                                    GA_AN_e
                                                                                        as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_17120: {
                                                                                GB_AN_e = *(*CGlobals::natn_e[iside as usize]
                                                                                    .offset(GA_AN_e as isize))
                                                                                    .offset(LB_AN_e as isize);
                                                                                Rn_e = *(*CGlobals::ncn_e[iside as usize].offset(GA_AN_e as isize))
                                                                                    .offset(LB_AN_e as isize);
                                                                                wanB = *CGlobals::WhatSpecies_e[iside as usize]
                                                                                    .offset(GB_AN_e as isize);
                                                                                tnoB = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                                                    .offset(wanB as isize);
                                                                                Bnum = *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                                                l1 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn_e as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                                l2 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn_e as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                                l3 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn_e as isize))
                                                                                    .offset(3 as ::core::ffi::c_int as isize);
                                                                                kRn = -(k2 * l2 as ::core::ffi::c_double
                                                                                    + k3 * l3 as ::core::ffi::c_double);
                                                                                si = sin(2.0f64
                                                                                    * PI
                                                                                    * kRn);
                                                                                co = cos(2.0f64
                                                                                    * PI
                                                                                    * kRn);
                                                                                if l1 == direction {
                                                                                    'port_c_scope_17134: {
                                                                                        'port_c_scope_17135: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tnoB {
                                                                                                'port_c_scope_17139: {
                                                                                                    if CGlobals::TRAN_dos_Kspace_grid2 == 1 as ::core::ffi::c_int
                                                                                                        && CGlobals::TRAN_dos_Kspace_grid3 == 1 as ::core::ffi::c_int
                                                                                                    {
                                                                                                        'port_c_scope_17142: {
                                                                                                            sum
                                                                                                                += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(GA_AN_e as isize))
                                                                                                                    .offset(LB_AN_e as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize)
                                                                                                                    * -(*GCL_R
                                                                                                                        .offset(
                                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                                        ))
                                                                                                                        .i;
                                                                                                        }
                                                                                                    } else {
                                                                                                        'port_c_scope_17143: {
                                                                                                            tmpr = -0.5f64
                                                                                                                * ((*GCL_R
                                                                                                                    .offset(
                                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                                    ))
                                                                                                                    .i
                                                                                                                    - (*GCL_A
                                                                                                                        .offset(
                                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                                        ))
                                                                                                                        .i);
                                                                                                            tmpi = 0.5f64
                                                                                                                * ((*GCL_R
                                                                                                                    .offset(
                                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                                    ))
                                                                                                                    .r
                                                                                                                    - (*GCL_A
                                                                                                                        .offset(
                                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                                        ))
                                                                                                                        .r);
                                                                                                            sum
                                                                                                                += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(GA_AN_e as isize))
                                                                                                                    .offset(LB_AN_e as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize) * (tmpr * co - tmpi * si);
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                j += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            LB_AN_e += 1;
                                                                        }
                                                                    }
                                                                    let fresh19 = &raw mut *(*(*Dos.offset(iw as isize))
                                                                        .offset(k as isize))
                                                                        .offset((Anum + i - 1 as ::core::ffi::c_int) as isize);
                                                                    *fresh19 = (*fresh19
                                                                        as ::core::ffi::c_double
                                                                        + k_op
                                                                            as ::core::ffi::c_float
                                                                            as ::core::ffi::c_double
                                                                            * sum
                                                                            / PI)
                                                                        as ::core::ffi::c_float;
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            GA_AN += 1;
                                        }
                                    }
                                    iside = 1 as ::core::ffi::c_int;
                                    direction = 1 as ::core::ffi::c_int;
                                    'port_c_scope_16493: {
                                        GA_AN = 1 as ::core::ffi::c_int;
                                        while GA_AN <= atomnum {
                                            'port_c_scope_16497: {
                                                wanA = *WhatSpecies.offset(GA_AN as isize);
                                                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                Anum = *MP.offset(GA_AN as isize);
                                                if *CGlobals::TRAN_region.offset(GA_AN as isize)
                                                    % 10 as ::core::ffi::c_int
                                                    == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_16503: {
                                                        GA_AN_e = *CGlobals::TRAN_Original_Id
                                                            .offset(GA_AN as isize);
                                                        'port_c_scope_16505: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_16509: {
                                                                    sum = 0.0f64;
                                                                    'port_c_scope_16511: {
                                                                        LB_AN_e =
                                                                            0 as ::core::ffi::c_int;
                                                                        while LB_AN_e
                                                                            <= *CGlobals::FNAN_e
                                                                                [iside as usize]
                                                                                .offset(
                                                                                    GA_AN_e
                                                                                        as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_16548: {
                                                                                GB_AN_e = *(*CGlobals::natn_e[iside as usize]
                                                                                    .offset(GA_AN_e as isize))
                                                                                    .offset(LB_AN_e as isize);
                                                                                Rn_e = *(*CGlobals::ncn_e[iside as usize].offset(GA_AN_e as isize))
                                                                                    .offset(LB_AN_e as isize);
                                                                                wanB = *CGlobals::WhatSpecies_e[iside as usize]
                                                                                    .offset(GB_AN_e as isize);
                                                                                tnoB = *CGlobals::Spe_Total_CNO_e[iside as usize]
                                                                                    .offset(wanB as isize);
                                                                                Bnum = *MP_e[iside as usize].offset(GB_AN_e as isize);
                                                                                l1 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn_e as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                                l2 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn_e as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                                l3 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn_e as isize))
                                                                                    .offset(3 as ::core::ffi::c_int as isize);
                                                                                kRn = -(k2 * l2 as ::core::ffi::c_double
                                                                                    + k3 * l3 as ::core::ffi::c_double);
                                                                                si = sin(2.0f64
                                                                                    * PI
                                                                                    * kRn);
                                                                                co = cos(2.0f64
                                                                                    * PI
                                                                                    * kRn);
                                                                                if l1 == direction {
                                                                                    'port_c_scope_16562: {
                                                                                        'port_c_scope_16563: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tnoB {
                                                                                                'port_c_scope_16567: {
                                                                                                    if CGlobals::TRAN_dos_Kspace_grid2 == 1 as ::core::ffi::c_int
                                                                                                        && CGlobals::TRAN_dos_Kspace_grid3 == 1 as ::core::ffi::c_int
                                                                                                    {
                                                                                                        'port_c_scope_16570: {
                                                                                                            sum
                                                                                                                += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(GA_AN_e as isize))
                                                                                                                    .offset(LB_AN_e as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize)
                                                                                                                    * -(*GCR_R
                                                                                                                        .offset(
                                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                                        ))
                                                                                                                        .i;
                                                                                                        }
                                                                                                    } else {
                                                                                                        'port_c_scope_16571: {
                                                                                                            tmpr = -0.5f64
                                                                                                                * ((*GCR_R
                                                                                                                    .offset(
                                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                                    ))
                                                                                                                    .i
                                                                                                                    - (*GCR_A
                                                                                                                        .offset(
                                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                                        ))
                                                                                                                        .i);
                                                                                                            tmpi = 0.5f64
                                                                                                                * ((*GCR_R
                                                                                                                    .offset(
                                                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                            - 1 as ::core::ffi::c_int) as isize,
                                                                                                                    ))
                                                                                                                    .r
                                                                                                                    - (*GCR_A
                                                                                                                        .offset(
                                                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * CGlobals::NUM_c + (Anum + i)
                                                                                                                                - 1 as ::core::ffi::c_int) as isize,
                                                                                                                        ))
                                                                                                                        .r);
                                                                                                            sum
                                                                                                                += *(*(*(*(*CGlobals::OLP_e[iside as usize]
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(GA_AN_e as isize))
                                                                                                                    .offset(LB_AN_e as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(j as isize) * (tmpr * co - tmpi * si);
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                j += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            LB_AN_e += 1;
                                                                        }
                                                                    }
                                                                    let fresh20 = &raw mut *(*(*Dos.offset(iw as isize))
                                                                        .offset(k as isize))
                                                                        .offset((Anum + i - 1 as ::core::ffi::c_int) as isize);
                                                                    *fresh20 = (*fresh20
                                                                        as ::core::ffi::c_double
                                                                        + k_op
                                                                            as ::core::ffi::c_float
                                                                            as ::core::ffi::c_double
                                                                            * sum
                                                                            / PI)
                                                                        as ::core::ffi::c_float;
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            GA_AN += 1;
                                        }
                                    }
                                }
                            }
                        }
                        k += 1;
                    }
                }
            }
            Miw += 1;
        }
    }
    free(GCR_A as *mut ::core::ffi::c_void);
    free(GCL_A as *mut ::core::ffi::c_void);
    free(GCR_R as *mut ::core::ffi::c_void);
    free(GCL_R as *mut ::core::ffi::c_void);
    free(v1 as *mut ::core::ffi::c_void);
    free(SigmaR as *mut ::core::ffi::c_void);
    free(SigmaL as *mut ::core::ffi::c_void);
    free(GRR as *mut ::core::ffi::c_void);
    free(GRL as *mut ::core::ffi::c_void);
    free(GCR as *mut ::core::ffi::c_void);
    free(GCA as *mut ::core::ffi::c_void);
    free(MP_e[1 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(MP_e[0 as ::core::ffi::c_int as usize] as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_16315: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_16335: {
                free(*iwIdx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(iwIdx as *mut ::core::ffi::c_void);
    free(r_energy as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_DFT_Dosout_Col(
    mut comm1: MPI_Comm,
    mut level_stdout: ::core::ffi::c_int,
    mut iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut Matomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut M2G: *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut SpeciesNum: ::core::ffi::c_int,
    mut filename: *mut ::core::ffi::c_char,
    mut filepath: *mut ::core::ffi::c_char,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut k_op: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut kloop0: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut num_kloop0: ::core::ffi::c_int = 0;
    let mut parallel_mode: ::core::ffi::c_int = 0;
    let mut op_flag: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut T_op_flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_k_ID: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Dos: *mut *mut *mut ::core::ffi::c_float =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_float>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut H1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut S1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    MPI_Comm_size(comm1, &raw mut numprocs0);
    MPI_Comm_rank(comm1, &raw mut myid0);
    dtime(&raw mut TStime);
    if myid0 == Host_ID {
        'port_c_scope_20580: {
            printf(b"<TRAN_DFT_Dosout>\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    TRAN_Set_MP(
        0 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut CGlobals::NUM_c,
        &raw mut i,
    );
    Dos = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_float>() as size_t)
            .wrapping_mul(CGlobals::tran_dos_energydiv as size_t),
    ) as *mut *mut *mut ::core::ffi::c_float;
    'port_c_scope_14976: {
        ik = 0 as ::core::ffi::c_int;
        while ik < CGlobals::tran_dos_energydiv {
            'port_c_scope_20464: {
                let fresh12 = &raw mut *Dos.offset(ik as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_float>() as size_t)
                        .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_float;
                'port_c_scope_20466: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_20470: {
                            let fresh13 =
                                &raw mut *(*Dos.offset(ik as isize)).offset(spin as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
                                    .wrapping_mul(CGlobals::NUM_c as size_t),
                            ) as *mut ::core::ffi::c_float;
                            'port_c_scope_20472: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::NUM_c {
                                    *(*(*Dos.offset(ik as isize)).offset(spin as isize))
                                        .offset(i as isize) = 0.0f32;
                                    i += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    op_flag = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::TRAN_dos_Kspace_grid2 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_14978: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_20399: {
                let fresh14 = &raw mut *op_flag.offset(i2 as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::TRAN_dos_Kspace_grid3 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_20401: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < CGlobals::TRAN_dos_Kspace_grid3 {
                        'port_c_scope_20405: {
                            *(*op_flag.offset(i2 as isize)).offset(i3 as isize) =
                                -(999 as ::core::ffi::c_int);
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    'port_c_scope_14979: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_20288: {
                'port_c_scope_20289: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < CGlobals::TRAN_dos_Kspace_grid3 {
                        'port_c_scope_20293: {
                            if *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                                < 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_20296: {
                                    if CGlobals::TRAN_dos_Kspace_grid2
                                        - 1 as ::core::ffi::c_int
                                        - i2
                                        == i2
                                        && CGlobals::TRAN_dos_Kspace_grid3
                                            - 1 as ::core::ffi::c_int
                                            - i3
                                            == i3
                                    {
                                        'port_c_scope_20299: {
                                            *(*op_flag.offset(i2 as isize)).offset(i3 as isize) =
                                                1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_20300: {
                                            *(*op_flag.offset(i2 as isize)).offset(i3 as isize) =
                                                2 as ::core::ffi::c_int;
                                            *(*op_flag.offset(
                                                (CGlobals::TRAN_dos_Kspace_grid2
                                                    - 1 as ::core::ffi::c_int
                                                    - i2)
                                                    as isize,
                                            ))
                                            .offset(
                                                (CGlobals::TRAN_dos_Kspace_grid3
                                                    - 1 as ::core::ffi::c_int
                                                    - i3)
                                                    as isize,
                                            ) = 0 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                            }
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_14981: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_20244: {
                'port_c_scope_20245: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < CGlobals::TRAN_dos_Kspace_grid3 {
                        'port_c_scope_20249: {
                            if (0 as ::core::ffi::c_int)
                                < *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                            {
                                T_knum += 1;
                            }
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    T_KGrids2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_double;
    T_KGrids3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_double;
    T_op_flag = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_int;
    T_k_ID = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(T_knum as size_t),
    ) as *mut ::core::ffi::c_int;
    T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_14987: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_20073: {
                k2 = -0.5f64
                    + (2.0f64 * i2 as ::core::ffi::c_double + 1.0f64)
                        / (2.0f64 * CGlobals::TRAN_dos_Kspace_grid2 as ::core::ffi::c_double)
                    + Shift_K_Point;
                'port_c_scope_20075: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < CGlobals::TRAN_dos_Kspace_grid3 {
                        'port_c_scope_20079: {
                            k3 = -0.5f64
                                + (2.0f64 * i3 as ::core::ffi::c_double + 1.0f64)
                                    / (2.0f64
                                        * CGlobals::TRAN_dos_Kspace_grid3 as ::core::ffi::c_double)
                                - Shift_K_Point;
                            if (0 as ::core::ffi::c_int)
                                < *(*op_flag.offset(i2 as isize)).offset(i3 as isize)
                            {
                                'port_c_scope_20083: {
                                    *T_KGrids2.offset(T_knum as isize) = k2;
                                    *T_KGrids3.offset(T_knum as isize) = k3;
                                    *T_op_flag.offset(T_knum as isize) =
                                        *(*op_flag.offset(i2 as isize)).offset(i3 as isize);
                                    T_knum += 1;
                                }
                            }
                        }
                        i3 += 1;
                    }
                }
            }
            i2 += 1;
        }
    }
    if numprocs0 < T_knum {
        'port_c_scope_19723: {
            parallel_mode = 0 as ::core::ffi::c_int;
            'port_c_scope_19879: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_19962: {
                        tmp = T_knum as ::core::ffi::c_double / numprocs0 as ::core::ffi::c_double;
                        S_knum = (ID as ::core::ffi::c_double * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int;
                        E_knum = ((ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * (tmp + 1.0e-12f64))
                            as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        if ID == numprocs0 - 1 as ::core::ffi::c_int {
                            E_knum = T_knum - 1 as ::core::ffi::c_int;
                        }
                        if E_knum < 0 as ::core::ffi::c_int {
                            E_knum = 0 as ::core::ffi::c_int;
                        }
                        'port_c_scope_19968: {
                            k = S_knum;
                            while k <= E_knum {
                                'port_c_scope_19972: {
                                    *T_k_ID.offset(k as isize) = ID;
                                }
                                k += 1;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tmp = T_knum as ::core::ffi::c_double / numprocs0 as ::core::ffi::c_double;
            S_knum = (myid0 as ::core::ffi::c_double * (tmp + 1.0e-12f64)) as ::core::ffi::c_int;
            E_knum = ((myid0 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                * (tmp + 1.0e-12f64)) as ::core::ffi::c_int
                - 1 as ::core::ffi::c_int;
            if myid0 == numprocs0 - 1 as ::core::ffi::c_int {
                E_knum = T_knum - 1 as ::core::ffi::c_int;
            }
            if E_knum < 0 as ::core::ffi::c_int {
                E_knum = 0 as ::core::ffi::c_int;
            }
            num_kloop0 = E_knum - S_knum + 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_19724: {
            parallel_mode = 1 as ::core::ffi::c_int;
            num_kloop0 = 1 as ::core::ffi::c_int;
            Num_Comm_World1 = T_knum;
            NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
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
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                comm1,
                myid0,
                numprocs0,
                Num_Comm_World1,
                &raw mut myworld1,
                MPI_CommWD1,
                NPROCS_ID1,
                Comm_World1,
                NPROCS_WD1,
                Comm_World_StartID1,
            );
            MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
            MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
            S_knum = myworld1;
            'port_c_scope_19737: {
                k = 0 as ::core::ffi::c_int;
                while k < T_knum {
                    'port_c_scope_19741: {
                        *T_k_ID.offset(k as isize) = *Comm_World_StartID1.offset(k as isize);
                    }
                    k += 1;
                }
            }
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    order_GA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    size_H1 = Get_OneD_HS_Col(
        0 as ::core::ffi::c_int,
        *nh.offset(0 as ::core::ffi::c_int as isize),
        &raw mut tmp,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    H1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14996: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_19596: {
                let fresh15 = &raw mut *H1.offset(spin as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(size_H1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    S1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_14998: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_19541: {
                size_H1 = Get_OneD_HS_Col(
                    1 as ::core::ffi::c_int,
                    *nh.offset(spin as isize),
                    *H1.offset(spin as isize),
                    MP,
                    order_GA,
                    My_NZeros,
                    SP_NZeros,
                    SP_Atoms,
                );
            }
            spin += 1;
        }
    }
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        CntOLP,
        S1,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    'port_c_scope_15000: {
        kloop0 = 0 as ::core::ffi::c_int;
        while kloop0 < num_kloop0 {
            'port_c_scope_16134: {
                kloop = S_knum + kloop0;
                k2 = *T_KGrids2.offset(kloop as isize);
                k3 = *T_KGrids3.offset(kloop as isize);
                k_op = *T_op_flag.offset(kloop as isize);
                if parallel_mode != 0 {
                    'port_c_scope_16141: {
                        TRAN_DFT_Kdependent_Col(
                            *MPI_CommWD1.offset(myworld1 as isize),
                            parallel_mode,
                            numprocs1,
                            myid1,
                            level_stdout,
                            iter,
                            SpinP_switch,
                            k2,
                            k3,
                            k_op,
                            order_GA,
                            H1,
                            S1,
                            nh,
                            ImNL,
                            CntOLP,
                            atomnum,
                            Matomnum,
                            WhatSpecies,
                            Spe_Total_CNO,
                            FNAN,
                            natn,
                            ncn,
                            M2G,
                            G2ID,
                            atv_ijk,
                            List_YOUSO,
                            SucceedReadingDMfile,
                            Dos,
                            EDM,
                            Eele0,
                            Eele1,
                        );
                    }
                } else {
                    'port_c_scope_16142: {
                        TRAN_DFT_Kdependent_Col(
                            comm1,
                            parallel_mode,
                            1 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                            level_stdout,
                            iter,
                            SpinP_switch,
                            k2,
                            k3,
                            k_op,
                            order_GA,
                            H1,
                            S1,
                            nh,
                            ImNL,
                            CntOLP,
                            atomnum,
                            Matomnum,
                            WhatSpecies,
                            Spe_Total_CNO,
                            FNAN,
                            natn,
                            ncn,
                            M2G,
                            G2ID,
                            atv_ijk,
                            List_YOUSO,
                            SucceedReadingDMfile,
                            Dos,
                            EDM,
                            Eele0,
                            Eele1,
                        );
                    }
                }
            }
            kloop0 += 1;
        }
    }
    MPI_Barrier(comm1);
    'port_c_scope_15002: {
        let mut Dos0: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
        Dos0 = malloc(
            (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
                .wrapping_mul(CGlobals::NUM_c as size_t),
        ) as *mut ::core::ffi::c_float;
        tmp = 1.0f64
            / (CGlobals::TRAN_dos_Kspace_grid2 * CGlobals::TRAN_dos_Kspace_grid3)
                as ::core::ffi::c_double;
        'port_c_scope_15982: {
            ik = 0 as ::core::ffi::c_int;
            while ik < CGlobals::tran_dos_energydiv {
                'port_c_scope_15994: {
                    'port_c_scope_15995: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_15999: {
                                MPI_Reduce(
                                    (*(*Dos.offset(ik as isize)).offset(spin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_float
                                        as *const ::core::ffi::c_void,
                                    Dos0.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_float
                                        as *mut ::core::ffi::c_void,
                                    CGlobals::NUM_c,
                                    &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                        as MPI_Op,
                                    Host_ID,
                                    comm1,
                                );
                                MPI_Barrier(comm1);
                                'port_c_scope_16002: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::NUM_c {
                                        *(*(*Dos.offset(ik as isize)).offset(spin as isize))
                                            .offset(i as isize) = (*Dos0.offset(i as isize)
                                            as ::core::ffi::c_double
                                            * tmp)
                                            as ::core::ffi::c_float;
                                        i += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
                ik += 1;
            }
        }
        free(Dos0 as *mut ::core::ffi::c_void);
    }
    if myid0 == Host_ID {
        'port_c_scope_15297: {
            let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
            let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
            let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
            let mut l: ::core::ffi::c_int = 0;
            let mut MaxL: ::core::ffi::c_int = 0;
            let mut r_energy: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut de: ::core::ffi::c_double = 0.;
            let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
            r_energy = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::tran_dos_energydiv as size_t),
            ) as *mut ::core::ffi::c_double;
            de = (CGlobals::tran_dos_energyrange[1 as ::core::ffi::c_int as usize]
                - CGlobals::tran_dos_energyrange[0 as ::core::ffi::c_int as usize])
                / CGlobals::tran_dos_energydiv as ::core::ffi::c_double;
            'port_c_scope_15305: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::tran_dos_energydiv {
                    'port_c_scope_15912: {
                        *r_energy.offset(i as isize) = CGlobals::tran_dos_energyrange
                            [0 as ::core::ffi::c_int as usize]
                            + de * i as ::core::ffi::c_double
                            + CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize];
                    }
                    i += 1;
                }
            }
            sprintf(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"%s%s.Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_15503: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_15504: {
                    printf(b"  write eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_eig,
                        b"mode        6\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"NonCol      0\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"N           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::NUM_c,
                    );
                    fprintf(
                        fp_eig,
                        b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        SpinP_switch,
                    );
                    fprintf(
                        fp_eig,
                        b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::tran_dos_energyrange[0 as ::core::ffi::c_int as usize],
                        CGlobals::tran_dos_energyrange[1 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp_eig,
                        b"Kgrid       %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                        1 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp_eig,
                        b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        atomnum,
                    );
                    fprintf(
                        fp_eig,
                        b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_15514: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= atomnum {
                            'port_c_scope_15771: {
                                fprintf(
                                    fp_eig,
                                    b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                    *WhatSpecies.offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"\nWhatSpecies>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"SpeciesNum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        SpeciesNum,
                    );
                    fprintf(
                        fp_eig,
                        b"<Spe_Total_CNO\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_15518: {
                        i = 0 as ::core::ffi::c_int;
                        while i < SpeciesNum {
                            'port_c_scope_15722: {
                                fprintf(
                                    fp_eig,
                                    b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                    *Spe_Total_CNO.offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"\nSpe_Total_CNO>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    MaxL = 4 as ::core::ffi::c_int;
                    fprintf(
                        fp_eig,
                        b"MaxL           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        4 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp_eig,
                        b"<Spe_Num_CBasis\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_15523: {
                        i = 0 as ::core::ffi::c_int;
                        while i < SpeciesNum {
                            'port_c_scope_15643: {
                                'port_c_scope_15644: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= MaxL {
                                        'port_c_scope_15656: {
                                            fprintf(
                                                fp_eig,
                                                b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                                *(*Spe_Num_CBasis.offset(i as isize))
                                                    .offset(l as isize),
                                            );
                                        }
                                        l += 1;
                                    }
                                }
                                fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"Spe_Num_CBasis>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_eig,
                        b"ChemP       %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::ChemP_e[0 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp_eig,
                        b"irange      %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_int,
                        CGlobals::tran_dos_energydiv - 1 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp_eig,
                        b"<Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_15528: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_15547: {
                                fprintf(
                                    fp_eig,
                                    b"%d %d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                    0 as ::core::ffi::c_int,
                                );
                                'port_c_scope_15549: {
                                    ik = 0 as ::core::ffi::c_int;
                                    while ik < CGlobals::tran_dos_energydiv {
                                        'port_c_scope_15561: {
                                            fprintf(
                                                fp_eig,
                                                b"%lf \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *r_energy.offset(ik as isize),
                                            );
                                        }
                                        ik += 1;
                                    }
                                }
                                fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                            spin += 1;
                        }
                    }
                    fprintf(
                        fp_eig,
                        b"Eigenvalues>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fclose(fp_eig);
                }
            }
            printf(b"  write eigenvectors\n\0" as *const u8 as *const ::core::ffi::c_char);
            sprintf(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"%s%s.Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
            );
            fp_ev = fopen(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_ev.is_null() {
                'port_c_scope_15320: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_ev as *mut ::core::ffi::c_char,
                    );
                }
            } else {
                'port_c_scope_15321: {
                    'port_c_scope_15322: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_15333: {
                                'port_c_scope_15334: {
                                    ik = 0 as ::core::ffi::c_int;
                                    while ik < CGlobals::tran_dos_energydiv {
                                        'port_c_scope_15338: {
                                            i_vec[2 as ::core::ffi::c_int as usize] =
                                                0 as ::core::ffi::c_int;
                                            i_vec[1 as ::core::ffi::c_int as usize] =
                                                i_vec[2 as ::core::ffi::c_int as usize];
                                            i_vec[0 as ::core::ffi::c_int as usize] =
                                                i_vec[1 as ::core::ffi::c_int as usize];
                                            if myid0 == Host_ID {
                                                fwrite(
                                                    &raw mut i_vec as *mut ::core::ffi::c_int
                                                        as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    3 as size_t,
                                                    fp_ev,
                                                );
                                            }
                                            'port_c_scope_15341: {
                                                GA_AN = 1 as ::core::ffi::c_int;
                                                while GA_AN <= atomnum {
                                                    'port_c_scope_15345: {
                                                        wanA = *WhatSpecies.offset(GA_AN as isize);
                                                        tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                        Anum = *MP.offset(GA_AN as isize);
                                                        fwrite(
                                                            (*(*Dos.offset(ik as isize))
                                                                .offset(spin as isize))
                                                            .offset(
                                                                (Anum - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                                as *mut ::core::ffi::c_float
                                                                as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_float,
                                                            >(
                                                            )
                                                                as size_t,
                                                            tnoA as size_t,
                                                            fp_ev,
                                                        );
                                                    }
                                                    GA_AN += 1;
                                                }
                                            }
                                        }
                                        ik += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    fclose(fp_ev);
                }
            }
            free(r_energy as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_15004: {
        ik = 0 as ::core::ffi::c_int;
        while ik < CGlobals::tran_dos_energydiv {
            'port_c_scope_15247: {
                'port_c_scope_15248: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_15264: {
                            free(*(*Dos.offset(ik as isize)).offset(spin as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        spin += 1;
                    }
                }
                free(*Dos.offset(ik as isize) as *mut ::core::ffi::c_void);
            }
            ik += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
    'port_c_scope_15006: {
        i2 = 0 as ::core::ffi::c_int;
        while i2 < CGlobals::TRAN_dos_Kspace_grid2 {
            'port_c_scope_15216: {
                free(*op_flag.offset(i2 as isize) as *mut ::core::ffi::c_void);
            }
            i2 += 1;
        }
    }
    free(op_flag as *mut ::core::ffi::c_void);
    free(T_KGrids2 as *mut ::core::ffi::c_void);
    free(T_KGrids3 as *mut ::core::ffi::c_void);
    free(T_op_flag as *mut ::core::ffi::c_void);
    free(T_k_ID as *mut ::core::ffi::c_void);
    if T_knum <= numprocs0 {
        'port_c_scope_15112: {
            if Num_Comm_World1 <= numprocs0 {
                'port_c_scope_15155: {
                    MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
                }
            }
            free(NPROCS_ID1 as *mut ::core::ffi::c_void);
            free(Comm_World1 as *mut ::core::ffi::c_void);
            free(NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(MPI_CommWD1 as *mut ::core::ffi::c_void);
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    free(order_GA as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    'port_c_scope_15018: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_15052: {
                free(*H1.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(H1 as *mut ::core::ffi::c_void);
    free(S1 as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_DFT_Dosout(
    mut comm1: MPI_Comm,
    mut level_stdout: ::core::ffi::c_int,
    mut iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut atomnum: ::core::ffi::c_int,
    mut Matomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut ncn: *mut *mut ::core::ffi::c_int,
    mut M2G: *mut ::core::ffi::c_int,
    mut G2ID: *mut ::core::ffi::c_int,
    mut atv_ijk: *mut *mut ::core::ffi::c_int,
    mut List_YOUSO: *mut ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut SpeciesNum: ::core::ffi::c_int,
    mut filename: *mut ::core::ffi::c_char,
    mut filepath: *mut ::core::ffi::c_char,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    dtime(&raw mut TStime);
    if SpinP_switch < 2 as ::core::ffi::c_int {
        'port_c_scope_8642: {
            TRAN_DFT_Dosout_Col(
                comm1,
                level_stdout,
                iter,
                SpinP_switch,
                nh,
                ImNL,
                CntOLP,
                atomnum,
                Matomnum,
                WhatSpecies,
                Spe_Total_CNO,
                FNAN,
                natn,
                ncn,
                M2G,
                G2ID,
                atv_ijk,
                List_YOUSO,
                Spe_Num_CBasis,
                SpeciesNum,
                filename,
                filepath,
                SucceedReadingDMfile,
                CDM,
                EDM,
                Eele0,
                Eele1,
            );
        }
    } else {
        'port_c_scope_8643: {
            TRAN_DFT_Dosout_NC(
                comm1,
                level_stdout,
                iter,
                SpinP_switch,
                nh,
                ImNL,
                CntOLP,
                atomnum,
                Matomnum,
                WhatSpecies,
                Spe_Total_CNO,
                FNAN,
                natn,
                ncn,
                M2G,
                G2ID,
                atv_ijk,
                List_YOUSO,
                Spe_Num_CBasis,
                SpeciesNum,
                filename,
                filepath,
                CDM,
                EDM,
                Eele0,
                Eele1,
            );
        }
    }
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{dcomplex, ompi_predefined_datatype_t, ompi_predefined_op_t, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_float: ompi_predefined_datatype_t;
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
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut MatomnumF_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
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
pub struct ompi_predefined_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
